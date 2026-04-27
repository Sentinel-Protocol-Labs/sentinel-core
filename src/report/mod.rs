use serde::Serialize;

#[derive(Serialize)]
pub struct Finding {
    pub severity: String,
    pub detector: String,
    pub message: String,
}

pub fn print(findings: &[Finding], format: &str) {
    if findings.is_empty() {
        println!("No vulnerabilities found.");
        return;
    }
    match format {
        "json" => println!("{}", serde_json::to_string_pretty(findings).unwrap()),
        _ => {
            for f in findings {
                println!("[{}] {} — {}", f.severity, f.detector, f.message);
            }
        }
    }
}
