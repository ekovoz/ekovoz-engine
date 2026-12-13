import { resolveOverlayEntryForOsis, resolveVerseWithOverlay } from "./mostrador/drawer_workshop.js";
import { FELICES_PLATE_TO_BIBLE_COORDINATE, parseInitialRouteAndLocale, resolveFelicesPlateCoord, serializeMostradorRouteQuery as serializeRouteCore } from "./mostrador/evangelios.js";
import { renderLocalizedFelicesPlateCardHtml } from "./mostrador/felices_stage_controller.js";
import { syncCanonicalPaperFormat } from "./mostrador/state_store.js";
import { ensureSupportedLocaleAssetsLoaded } from "./mostrador/language_capability_core.js";
export { FELICES_PLATE_TO_BIBLE_COORDINATE, parseInitialRouteAndLocale };
export const LANGUAGE_PACKS = Object.freeze("en|English,es|Español,bn-BD|Bengali BD|বাংলা|Beng,bn-IN|Bengali IN|বাংলা|Beng,fr|Français,pt|Português,it|Italiano,id|Indonesia,tr|Türkçe,ru|Русский||Cyrl,zh-Hans|中文||Hans,ja|日本語||Jpan,ko|한국어||Kore,hi|हिन्दी||Deva,bn|বাংলা||Beng,ar|العربية||Arab|rtl,ur|اردو||Aran|rtl,fa|فارسی||Arab|rtl".split(",").map(s=>{const[code,name,a,script="Latn",dir="ltr"]=s.split("|");return{code,name,autonym:a||name,dir,script};}));
const N=27,D=()=>typeof document!=="undefined"?document:null,$=(d,id)=>d?.getElementById?.(id),L=x=>S(x).toLowerCase(),clp=(v,h,d=1)=>Math.max(1,Math.min(h,Number(v)||d)),S=(v,d="")=>String(v||d).trim(),gL=(d,o)=>o||stRef?.lang||$(d,"langSelect")?.value||"es",gUi=(d,uO,st)=>S(uO||st?.uiLocale||$(d,"langSelect")?.value||d?.documentElement?.lang||"es","es"),dirOf=l=>LANGUAGE_PACKS.find(p=>p.code===l||p.code===pLc(l))?.dir||"ltr",sA=(e,k,v)=>e?.setAttribute?.(k,v);
let pIdx=24,sIdx=0,pFmt="a4",onC=null,stRef=null;
const getFc=()=>FELICES_PLATE_TO_BIBLE_COORDINATE,uC=new Map(),fC=new Map(),pLc=l=>(S(l).includes("-")?S(l).split("-")[0]:null);
export const getActivePlateIndex=()=>pIdx;
export function setActivePlateIndex(i,d=D()){pIdx=clp(i,N,1);updateFocalPlate(d);return pIdx;}
export function registerPlateCoordinateListener(fn){onC=typeof fn==="function"?fn:null;}
export const resolvePlateForBibleCoordinate=(b="MAT",ch=5,v=3,cur=pIdx,opts={})=>resolveFelicesPlateCoord(b,ch,v,cur,opts);
export const serializeMostradorRouteQuery=(st={})=>serializeRouteCore(st,pIdx);
export function resolveDistLangSlug(l){const r=S(l,"en");return r==="zh-Hans"||r==="zh"?"zh":r.startsWith("bn")?"bn":LANGUAGE_PACKS.find(p=>p.code===r)?.code||"en";}
export function getPlateUrl(i=pIdx){return `/assets/felices/plates/${String(clp(i,N)).padStart(2,"0")}.jpg`;}
export function resolveFelicesStrings(loc,cats={}){
  const gC=l=>{const x=l&&(cats[l]||uC.get(l));return x?.messages||x||{};},e=gC("en"),c=gC(loc),p=gC(pLc(loc)),o={};
  for(const k of new Set([...Object.keys(e),...Object.keys(p),...Object.keys(c)]))if(k.startsWith("felices.")){const v=c[k]||p[k]||e[k];if(v!==undefined)o[k.slice(8)]=o[k]=v;}
  return o;
}
export function resolveFelicesPlateVerse(i,loc,byL={},st=stRef){
  const gV=l=>{const x=l&&(byL[l]||fC.get(l));return x?.plate_verses||x?.plateVerses||{};},k=String(i),fc=getFc(),c=fc[clp(i,N,24)]||fc[24],os=`${c.book}.${c.chapter}.${c.verse}`;
  const fb=`${S(loc).startsWith("es")?"«Bienaventurados»":"“Blessed”"} (${c.book} ${c.chapter}:${c.verse})`,r=gV(loc)[k]||gV(pLc(loc))[k]||gV("en")[k]||fb;
  return resolveVerseWithOverlay(st,loc,os,r);
}
const ensureLocaleLoaded=(loc,fn=typeof fetch==="function"?fetch:null)=>ensureSupportedLocaleAssetsLoaded({loc,uiCache:uC,felicesCache:fC,fetchImpl:fn});
const D16=["es","en","fr","pt","it","id","tr","ru","zh-Hans","ja","ko","hi","bn","ar","ur","fa"];
export function updateDownloadLinks(doc=D(),lO=""){
  if(!doc)return null;const r=S(gL(doc,lO),"en"),d=r==="zh"||r==="zh-Hans"?"zh-Hans":r.startsWith("bn")?"bn":D16.includes(r)?r:resolveDistLangSlug(r),pL=D16.includes(d)?d:"en",f=pFmt==="letter"?"letter":"a4",sH=`dist/${pL}/v1/mostrador/felices-${pL}-v1-sheets.pdf`,bH=`dist/${pL}/v1/mostrador/felices-${pL}-v1-booklet.pdf`;
  for(const[id,h,fn]of[["linkSheets",sH,`felices-${pL}-v1-sheets-${f}.pdf`],["linkBooklet",bH,`felices-${pL}-v1-booklet-${f}.pdf`]]){const e=$(doc,id);if(e){e.href=h;sA(e,"download",fn);}}
  return{distLang:pL,sheetsHref:sH,bookletHref:bH,paperFormat:pFmt};
}
export function setPaperFormat(f,d=D()){pFmt=f==="letter"?"letter":"a4";if(stRef&&typeof stRef==="object"){stRef.paperFormat=pFmt;stRef.felicesPaperFormat=pFmt;if(stRef.store)syncCanonicalPaperFormat(stRef.store,pFmt);}const sel=$(d,"kindlePaperFormatSelector");if(sel&&sel.value&&sel.value!=="b70"&&sel.value!==pFmt)sel.value=pFmt;if(!d)return pFmt;for(const[id,on]of[["toggleA4",pFmt==="a4"],["toggleCarta",pFmt!=="a4"]]){const b=$(d,id),s=String(on);b?.classList?.toggle?.("active",on);sA(b,"aria-checked",s);sA(b,"aria-pressed",s);}updateDownloadLinks(d);return pFmt;}
export function updateFocalPlate(d=D(),lO="",n=true,uO="",st=stRef){
  if(!d)return;const l=gL(d,lO),uL=gUi(d,uO,st),isEs=L(uL).startsWith("es"),isEn=!isEs,pW=resolveFelicesStrings(uL).plateLabel||(isEn?"Plate":"Lámina"),lb=`${pW} ${pIdx} / ${N}`,u=getPlateUrl(pIdx).slice(1),fc=getFc(),c=fc[pIdx]||fc[24],os=`${c.book}.${c.chapter}.${c.verse}`,tx=resolveFelicesPlateVerse(pIdx,l,{},st),ov=resolveOverlayEntryForOsis(st,l,os),dI=clp((c.beatitudeIndex||0)+1,12),g=id=>$(d,id),tDir=dirOf(l);
  const im=g("focalPlateImg"),id=g("plateIndexText"),vE=g("focalPlateVerse"),cI=g("carouselImg"),cC=g("carouselCaption"),fFr=g("focalPlateFrame"),esC=L(l).startsWith("es");
  let loc=g("focalPlateLocalizedArt");
  if(!loc&&fFr&&d.createElement){loc=d.createElement("div");loc.id="focalPlateLocalizedArt";loc.className="felices-localized-plate-host";fFr.insertBefore?.(loc,im?.nextSibling||null);}
  const hideSpanishCover=pIdx===1&&!esC;
  if(im){im.src=u;im.alt=lb;im.hidden=hideSpanishCover;}
  if(loc){
    if(hideSpanishCover){
      loc.innerHTML=renderLocalizedFelicesPlateCardHtml({plateIndex:pIdx,totalPlates:N,lang:l,uiLocale:uL,verseText:tx,refLabel:`${c.book} ${c.chapter}:${c.verse}`,dir:tDir});
      loc.hidden=false;
    }else{
      loc.hidden=true;
    }
  }
  const isoRtlRef=(t,d)=>d==="rtl"?String(t||"").replace(/\(([^()]*?\d+:\d+[^()]*?)\)/g,(_,inner)=>`\u2067(${inner.replace(/ /g,"\u00A0").replace(/\d+:\d+[a-z]?/gi,m=>`\u2066${m}\u2069`)})\u2069`):String(t||"");
  if(id){id.textContent=lb;sA(id,"data-osis-ref",os);}if(vE){vE.textContent=isoRtlRef(tx,tDir);vE.hidden=false;sA(vE,"data-osis-ref",os);sA(vE,"data-overlay-authority",ov?.authorityTier||"");sA(vE,"dir",tDir);sA(vE,"lang",l);}if(cI)cI.src=u;if(cC)cC.textContent=tx;
  sIdx=pIdx<=11?0:pIdx<=23?1:2;for(let j=0;j<3;j++)g(`termPill_${j+1}`)?.classList?.toggle("active",j===sIdx);
  for(const[k,v]of[["felicesPlateSelect",`${pIdx}`],["felicesDichaSelect",`${dI}`]]){const e=g(k);if(e&&e.value!==v)e.value=v;}
  const isFa=L(uL).startsWith("fa"),isAr=L(uL).startsWith("ar"),isUr=L(uL).startsWith("ur"),isFr=L(uL).startsWith("fr"),isPt=L(uL).startsWith("pt");
  const plPfx=isFa?"لوحه":isAr?"لوحة":isUr?"لوح":isFr?"Pl.":isPt?"Lâm.":isEs?"Lám.":"Pl.";
  for(const o of g("felicesPlateSelect")?.options||[]){const pn=Number(o.value)||1,coord=getFc()[pn];if(coord){const bk=coord.book==="REV"?(isFa?"مکا":isAr?"رؤ":isUr?"مکا":isEn?"Rev":"Ap"):(isFa?"مت":isAr?"مت":isUr?"مت":isEn?"Mt":"Mt"),r0=`${bk} ${coord.chapter}:${coord.verse}`;sA(o,"data-plate-num",String(pn));sA(o,"data-plate-ref",r0);o.textContent=`${plPfx} ${pn}/27 · ${r0}`;}}
  if(isEs||L(uL).startsWith("en"))for(const o of g("felicesDichaSelect")?.options||[]){const t=S(o.textContent).replace(/\s*·\s*/g," · ").replace(/\s+\(/," · ").replace(/\)\s*$/,"");o.textContent=isEn?t.replace(/^Dicha\b/,"Beatitude").replace(/\bSal\b/g,"Ps"):t.replace(/^Beatitude\b/,"Dicha").replace(/\bPs\b/g,"Sal");}
  const openLbl=(uC.size?resolveFelicesStrings(uL).open_in_bible:"")||st?.i18nCatalog?.messages?.["felices.open_in_bible"]||globalThis.__ekovozI18nCatalog?.messages?.["felices.open_in_bible"]||(isEs?"Abrir pasaje en La Biblia":"Open passage in The Bible");
  const ob=g("btnFelicesOpenInBible");if(ob){sA(ob,"data-felices-osis",os);ob.textContent=`${openLbl} (${c.book} ${c.chapter}:${c.verse})`;}if(n)onC?.({plateIndex:pIdx,dichaIndex:dI,book:c.book,chapter:c.chapter,verse:c.verse});
}
export function syncI18nUiFromState(st = {}, d = D()) { if (st && typeof st === "object") stRef = st; if (st.activePlateIndex !== undefined || st.plate !== undefined) pIdx = clp(st.activePlateIndex ?? st.plate, N, 24); else if (st.book && st.chapter && st.verse) pIdx = resolvePlateForBibleCoordinate(st.book, st.chapter, st.verse, pIdx); if (st.paperFormat || st.format) setPaperFormat(L(st.paperFormat || st.format), d); const l = S(st.lang || gL(d), "es"), u = gUi(d, st.uiLocale, st); updateDownloadLinks(d, l); updateFocalPlate(d, l, false, u, st); if (d) { Promise.all([ensureLocaleLoaded(l), ensureLocaleLoaded(u)]).then(() => updateFocalPlate(d, l, false, u, st)).catch(() => { }); } return { plateIndex: pIdx, paperFormat: pFmt }; }
export const nextPlate = (d = D()) => (pIdx = pIdx < N ? pIdx + 1 : 1, updateFocalPlate(d), pIdx);
export const prevPlate = (d = D()) => (pIdx = pIdx > 1 ? pIdx - 1 : N, updateFocalPlate(d), pIdx);
export const nextSlide = nextPlate;
export const prevSlide = prevPlate;
export function openActivePlateZoom(d = D()) { if (!d) return; const l = gL(d), mI = $(d, "plateModalImg"), mC = $(d, "plateModalCaption"); if (mI) mI.src = getPlateUrl(pIdx).slice(1); if (mC) mC.textContent = resolveFelicesPlateVerse(pIdx, l); openModal("plateModal", d); }
export const printActivePlate = (w = typeof window !== "undefined" ? window : null) => w?.print?.();
export const setSlide = (i = 0, d = D()) => { const n = Number(i) || 0; pIdx = n >= 3 && n <= N ? clp(n, N) : [1, 12, 24][((n % 3) + 3) % 3]; updateFocalPlate(d); return sIdx; };
export function applyAriaLabelsToDom(r, d = {}) { const m = d.messages || d || {}; for (const e of r?.querySelectorAll?.("[data-i18n-aria-label]") || []) { const v = m[e.getAttribute("data-i18n-aria-label") || ""]; if (typeof v === "string" && v.trim()) { sA(e, "aria-label", v); sA(e, "title", v); } } }
const MD = new Set(["previewModal", "plateModal"]);
export const openModal = (id, d = D()) => { if (S(id) === "previewModal") updateFocalPlate(d, "", false); if (MD.has(S(id))) $(d, id)?.showModal?.(); };
export const closeModal = (id, d = D()) => { if (MD.has(S(id))) $(d, id)?.close?.(); };
export const syncFelicesWithCorpusLang = async (l, d = D()) => { if (!d) return; const u = gUi(d, "", stRef); await Promise.all([ensureLocaleLoaded(l), ensureLocaleLoaded(u)]); updateDownloadLinks(d, l); updateFocalPlate(d, l, false, u, stRef); };
export async function updateUI(doc = D()) {
  if (!doc) return; const l = gUi(doc, "", stRef), textL = S(stRef?.lang || l, l); await Promise.all([ensureLocaleLoaded(l), ensureLocaleLoaded(textL)]); const pk = LANGUAGE_PACKS.find(p => p.code === l) || LANGUAGE_PACKS[0], t = resolveFelicesStrings(l), wCat = uC.get(textL) || uC.get(pLc(textL)), tWork = wCat ? resolveFelicesStrings(textL) : t;
  doc.documentElement.lang = pk.code; doc.documentElement.dir = pk.dir;
  for (const s of "categoryBadge:badge,workTitle:title,workDesc:desc,btnTitleSheets,btnSubSheets,btnTitleBooklet,btnSubBooklet,opticalTriggerText:opticalTrigger,offlineBadgeText:offlineBadge,footerNote,btnPrintPlateText:btnPrintPlate,foldGuideTrigger,nameCarta,subCarta:subCarta|labelCartaSub,nameA4,subA4:subA4|labelA4Sub,focalPlateZoomHintText:tapToZoom".split(",")) { const [id, k = id] = s.split(":"), [k1, k2] = k.split("|"), e = $(doc, id), src = id === "categoryBadge" || id === "workTitle" || id === "workDesc" ? tWork : t, v = src[k1] || (k2 && src[k2]); if (e && v) e.textContent = v; }
  applyAriaLabelsToDom(doc, uC.get(l) || uC.get("en") || {}); updateDownloadLinks(doc, textL); updateFocalPlate(doc, textL, false, l, stRef);
}
