use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn make_temp_dir(label: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "ekovoz_inbox_triage_test_{}_{}",
        label,
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp test dir");
    dir
}

#[test]
fn test_triage_inbox_enforces_quorum_8_locks_and_multiuser_consensus() {
    let temp = make_temp_dir("quorum");
    let batches_dir = temp.join("batches");
    fs::create_dir_all(&batches_dir).unwrap();

    let batch1 = serde_json::json!({
        "version": "ekovoz-batch-v1",
        "lang": "es",
        "ui_locale": "es",
        "created_at_day": "2026-11-28",
        "items": [
            {
                "kind": "suggestion",
                "ref": "JHN.1.1",
                "strong_id": "G0746",
                "old_text": "En el principio era el Verbo",
                "new_text": "En el principio existia la Palabra",
                "reason_tag": "naturalness",
                "note": "Mas natural"
            },
            {
                "kind": "suggestion",
                "ref": "GEN.1.1",
                "strong_id": "H0430",
                "old_text": "En el principio creo Dios los cielos y la tierra",
                "new_text": "Al comienzo creo Dios los cielos y la tierra.",
                "reason_tag": "naturalness",
                "note": "Solo 1 envio por ahora"
            },
            {
                "kind": "suggestion",
                "ref": "MAT.5.3",
                "strong_id": "G3107",
                "old_text": "Bienaventurados los pobres en espiritu",
                "new_text": "As an AI Dichosos los humildes \"sin cerrar",
                "reason_tag": "other",
                "note": ""
            },
            {
                "kind": "approved",
                "ref": "PSA.23.1",
                "strong_id": "",
                "old_text": "El Senor es mi pastor",
                "new_text": "",
                "reason_tag": "naturalness",
                "note": ""
            }
        ]
    });

    let batch2 = serde_json::json!({
        "version": "ekovoz-batch-v1",
        "lang": "es",
        "ui_locale": "es",
        "created_at_day": "2026-11-28",
        "items": [
            {
                "kind": "suggestion",
                "ref": "JHN.1.1",
                "strong_id": "G0746",
                "old_text": "En el principio era el Verbo",
                "new_text": "En el principio existia la Palabra",
                "reason_tag": "naturalness",
                "note": "Segundo revisor"
            },
            {
                "kind": "approved",
                "ref": "PSA.23.1",
                "strong_id": "",
                "old_text": "El Senor es mi pastor",
                "new_text": "",
                "reason_tag": "naturalness",
                "note": ""
            }
        ]
    });

    fs::write(batches_dir.join("sub_01.json"), serde_json::to_string_pretty(&batch1).unwrap()).unwrap();
    fs::write(batches_dir.join("sub_02.md"), format!("Issue:\n```json\n{}\n```\n", serde_json::to_string_pretty(&batch2).unwrap())).unwrap();

    let out_report = temp.join("report.json");
    let exe = env!("CARGO_BIN_EXE_ekovoz-cli");
    let output = Command::new(exe)
        .args([
            "triage-inbox",
            "--lang",
            "es",
            "--input",
            batches_dir.to_str().unwrap(),
            "--min-reviewers",
            "2",
            "--out",
            out_report.to_str().unwrap(),
        ])
        .output()
        .expect("run ekovoz-cli triage-inbox");

    assert!(
        output.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&output.stderr)
    );

    let report: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&out_report).unwrap()).unwrap();
    assert_eq!(report["batches_parsed"], 2);

    let suggestions = report["suggestions"].as_array().unwrap();
    let jhn = suggestions
        .iter()
        .find(|s| s["target_ref"] == "JHN.1.1")
        .expect("JHN.1.1 present");
    assert_eq!(jhn["distinct_submissions"], 2);
    assert_eq!(jhn["eight_locks_passed"], true);
    assert_eq!(jhn["status"], "READY_FOR_CASCADE");

    let gen_row = suggestions
        .iter()
        .find(|s| s["target_ref"] == "GEN.1.1")
        .expect("GEN.1.1 present");
    assert_eq!(gen_row["distinct_submissions"], 1);
    assert_eq!(gen_row["status"], "QUARANTINE_NEEDS_MORE_REVIEWERS");

    let mat = suggestions
        .iter()
        .find(|s| s["target_ref"] == "MAT.5.3")
        .expect("MAT.5.3 present");
    assert_eq!(mat["eight_locks_passed"], false);
    assert_eq!(mat["status"], "REJECTED_EIGHT_LOCKS");

    let psa = report["approvals"]
        .as_array()
        .unwrap()
        .iter()
        .find(|a| a["target_ref"] == "PSA.23.1")
        .expect("PSA.23.1 approval aggregated");
    assert_eq!(psa["approved_confirmations"], 2);

    let _ = fs::remove_dir_all(&temp);
}
