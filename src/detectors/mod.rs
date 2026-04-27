use crate::report::Finding;

/// Run all detectors against the contract source.
pub fn run_all(contract_path: &str) -> Vec<Finding> {
    let source = std::fs::read_to_string(contract_path).unwrap_or_default();
    let mut findings = vec![];

    findings.extend(detect_missing_auth(&source));
    // TODO: implement detect_integer_overflow detector
    // TODO: implement detect_unprotected_admin detector
    // TODO: implement detect_missing_event_emission detector

    findings
}

/// Detects missing require_auth() calls on state-mutating functions.
fn detect_missing_auth(source: &str) -> Vec<Finding> {
    let mut findings = vec![];
    for (i, line) in source.lines().enumerate() {
        if line.contains("pub fn") && !line.contains("balance") {
            let context: Vec<&str> = source.lines().skip(i).take(5).collect();
            let has_auth = context.iter().any(|l| l.contains("require_auth"));
            if !has_auth {
                findings.push(Finding {
                    severity: "HIGH".to_string(),
                    detector: "missing-auth".to_string(),
                    message: format!("Function at line {} may be missing require_auth()", i + 1),
                });
            }
        }
    }
    findings
}
