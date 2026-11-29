//! Árbol de Marcadores `/Outlines` para PDFs Bíblicos (`SLICE-EKO-V2G-02`, `ARB-EKOVOZ-90`).
//! Extraído por costura conexa `LCOM4` (`C2`, `contig=95%`, `∂(C)=0`) desde `pdf_builder.rs`.

pub struct BibleOutlineEntry {
    pub level: usize,
    pub title: String,
    pub page: u32,
}

/// Codifica un título de marcador PDF: `PDFDocEncoding` (≡ Latin-1 en los imprimibles) cuando todos los
/// caracteres caben en un byte imprimible, y UTF-16BE con BOM en otro caso (ISO 32000-1 §7.9.2.2).
pub(crate) fn encode_pdf_text_string(title: &str) -> Vec<u8> {
    let fits_latin1 = title
        .chars()
        .all(|c| (c as u32) <= 0xFF && !c.is_control() && !(0x80..=0xA0).contains(&(c as u32)));
    if fits_latin1 {
        title.chars().map(|c| c as u32 as u8).collect()
    } else {
        let mut out = vec![0xFE, 0xFF];
        for unit in title.encode_utf16() {
            out.extend_from_slice(&unit.to_be_bytes());
        }
        out
    }
}

/// Instala el árbol `/Outlines` en un PDF ensamblado escribiendo diccionarios mínimos
/// (`/Title /Parent /Prev /Next /First /Last /Count /Dest [p /Fit]`).
pub fn install_bible_outline(
    pdf_bytes: &[u8],
    entries: &[BibleOutlineEntry],
) -> Result<Vec<u8>, String> {
    use lopdf::{Dictionary, Object, StringFormat};

    struct Node {
        title: String,
        page: u32,
        level: usize,
        children: Vec<usize>,
    }

    let mut doc = lopdf::Document::load_mem(pdf_bytes)
        .map_err(|e| format!("PDF ilegible para instalar /Outlines: {}", e))?;
    let pages = doc.get_pages();
    let page_count = pages.len();
    if page_count == 0 {
        return Err("El PDF no tiene páginas".to_string());
    }

    let mut nodes: Vec<Node> = Vec::with_capacity(entries.len());
    let mut roots: Vec<usize> = Vec::new();
    let mut parent_stack: Vec<usize> = Vec::new();
    for entry in entries {
        if entry.level == 0 {
            return Err(format!("Nivel 0 inválido en «{}»", entry.title));
        }
        if entry.page == 0 || entry.page as usize > page_count {
            return Err(format!(
                "«{}» apunta a la página {} de {}",
                entry.title, entry.page, page_count
            ));
        }
        while parent_stack
            .last()
            .is_some_and(|&p| nodes[p].level >= entry.level)
        {
            parent_stack.pop();
        }
        let idx = nodes.len();
        match parent_stack.last() {
            Some(&parent) => {
                if nodes[parent].level + 1 != entry.level {
                    return Err(format!(
                        "«{}» salta del nivel {} al {}",
                        entry.title, nodes[parent].level, entry.level
                    ));
                }
                nodes[parent].children.push(idx);
            }
            None => {
                if entry.level != 1 {
                    return Err(format!(
                        "«{}» no tiene padre en el nivel {}",
                        entry.title,
                        entry.level - 1
                    ));
                }
                roots.push(idx);
            }
        }
        nodes.push(Node {
            title: entry.title.clone(),
            page: entry.page,
            level: entry.level,
            children: Vec::new(),
        });
        parent_stack.push(idx);
    }
    if nodes.is_empty() {
        return Err("No hay entradas de /Outlines".to_string());
    }

    let root_id = doc.new_object_id();
    let ids: Vec<lopdf::ObjectId> = (0..nodes.len()).map(|_| doc.new_object_id()).collect();

    fn visible_count(nodes: &[Node], idx: usize) -> i64 {
        nodes[idx].children.len() as i64
    }

    let write_siblings = |doc: &mut lopdf::Document,
                          siblings: &[usize],
                          parent: lopdf::ObjectId|
     -> Result<(), String> {
        for (pos, &idx) in siblings.iter().enumerate() {
            let node = &nodes[idx];
            let page_id = *pages
                .get(&node.page)
                .ok_or_else(|| format!("No existe la página {}", node.page))?;
            let mut dict = Dictionary::new();
            dict.set(
                "Title",
                Object::String(encode_pdf_text_string(&node.title), StringFormat::Literal),
            );
            dict.set("Parent", Object::Reference(parent));
            if pos > 0 {
                dict.set("Prev", Object::Reference(ids[siblings[pos - 1]]));
            }
            if pos + 1 < siblings.len() {
                dict.set("Next", Object::Reference(ids[siblings[pos + 1]]));
            }
            if let (Some(&first), Some(&last)) = (node.children.first(), node.children.last()) {
                dict.set("First", Object::Reference(ids[first]));
                dict.set("Last", Object::Reference(ids[last]));
                let count = visible_count(&nodes, idx);
                dict.set(
                    "Count",
                    Object::Integer(if node.level == 1 { count } else { -count }),
                );
            }
            dict.set(
                "Dest",
                Object::Array(vec![
                    Object::Reference(page_id),
                    Object::Name(b"Fit".to_vec()),
                ]),
            );
            doc.objects.insert(ids[idx], Object::Dictionary(dict));
        }
        Ok(())
    };

    write_siblings(&mut doc, &roots, root_id)?;
    let mut queue: Vec<usize> = roots.clone();
    while let Some(idx) = queue.pop() {
        if !nodes[idx].children.is_empty() {
            let children = nodes[idx].children.clone();
            write_siblings(&mut doc, &children, ids[idx])?;
            queue.extend(children);
        }
    }

    let root_visible: i64 =
        roots.len() as i64 + roots.iter().map(|&r| visible_count(&nodes, r)).sum::<i64>();
    let mut root_dict = Dictionary::new();
    root_dict.set("Type", Object::Name(b"Outlines".to_vec()));
    root_dict.set("First", Object::Reference(ids[roots[0]]));
    root_dict.set(
        "Last",
        Object::Reference(ids[*roots.last().unwrap_or(&roots[0])]),
    );
    root_dict.set("Count", Object::Integer(root_visible));
    doc.objects.insert(root_id, Object::Dictionary(root_dict));

    let catalog = doc
        .catalog_mut()
        .map_err(|e| format!("Catálogo ilegible: {}", e))?;
    catalog.set("Outlines", Object::Reference(root_id));
    catalog.set("PageMode", Object::Name(b"UseOutlines".to_vec()));

    let mut out = Vec::with_capacity(pdf_bytes.len() + entries.len() * 96);
    doc.save_to(&mut out)
        .map_err(|e| format!("No se pudo serializar el PDF con /Outlines: {}", e))?;
    Ok(out)
}
