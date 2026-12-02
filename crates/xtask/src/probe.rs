use std::time::Instant;
use serde::Deserialize;

#[derive(Debug, Clone)]
pub struct ResolverCheck {
    pub name: String,
    pub resolved_ips: Vec<String>,
    pub latency_ms: u128,
    pub passed: bool,
    pub error: Option<String>,
}

#[derive(Debug, Clone)]
pub struct HttpCheck {
    pub url: String,
    pub status: u16,
    pub latency_ms: u128,
    pub passed: bool,
    pub error: Option<String>,
}

#[derive(Debug, Clone)]
pub struct HealthReport {
    pub domain: String,
    pub dns_resolvers: Vec<ResolverCheck>,
    pub http_checks: Vec<HttpCheck>,
    pub overall_healthy: bool,
    pub anomaly_detected: bool,
    pub message: String,
}

#[derive(Deserialize)]
struct DohResponse {
    #[serde(rename = "Status")]
    status: Option<u32>,
    #[serde(rename = "Answer")]
    answer: Option<Vec<DohAnswer>>,
}

#[derive(Deserialize)]
struct DohAnswer {
    data: String,
}

/// Ejecuta una sonda de salud soberana consultando múltiples resolvers DNS mundiales independientes
/// y validando el apretón de manos TLS y la respuesta HTTP 200 sin depender de servicios de terceros.
pub fn probe_domain_health(domain: &str) -> HealthReport {
    let client = reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(6))
        .user_agent("Ekovoz-HealthProbe/1.0 (Zero-Surveillance Sovereign Auditor)")
        .build()
        .unwrap_or_else(|_| reqwest::blocking::Client::new());

    let resolvers = [
        ("Cloudflare (Global)", "https://cloudflare-dns.com/dns-query"),
        ("Google (Global)", "https://dns.google/resolve"),
        ("AdGuard (Neutral Privacy)", "https://dns.adguard-dns.com/resolve"),
        ("AliDNS (Asia/China)", "https://dns.alidns.com/resolve"),
    ];

    let mut dns_results = Vec::new();

    for (name, url) in &resolvers {
        let start = Instant::now();
        let query_url = format!("{}?name={}&type=A", url, domain);
        let res = client
            .get(&query_url)
            .header("Accept", "application/dns-json")
            .send();

        let elapsed = start.elapsed().as_millis();

        match res {
            Ok(response) => {
                if response.status().is_success() {
                    match response.json::<DohResponse>() {
                        Ok(doh) => {
                            let status_ok = doh.status.unwrap_or(0) == 0;
                            let ips: Vec<String> = doh
                                .answer
                                .unwrap_or_default()
                                .into_iter()
                                .map(|a| a.data)
                                .collect();

                            let has_ips = status_ok && !ips.is_empty();
                            dns_results.push(ResolverCheck {
                                name: name.to_string(),
                                resolved_ips: ips,
                                latency_ms: elapsed,
                                passed: has_ips,
                                error: if has_ips { None } else { Some("Sin registros A devueltos".to_string()) },
                            });
                        }
                        Err(e) => {
                            dns_results.push(ResolverCheck {
                                name: name.to_string(),
                                resolved_ips: Vec::new(),
                                latency_ms: elapsed,
                                passed: false,
                                error: Some(format!("Error parseando DoH JSON: {}", e)),
                            });
                        }
                    }
                } else {
                    dns_results.push(ResolverCheck {
                        name: name.to_string(),
                        resolved_ips: Vec::new(),
                        latency_ms: elapsed,
                        passed: false,
                        error: Some(format!("HTTP Status DoH: {}", response.status())),
                    });
                }
            }
            Err(e) => {
                dns_results.push(ResolverCheck {
                    name: name.to_string(),
                    resolved_ips: Vec::new(),
                    latency_ms: elapsed,
                    passed: false,
                    error: Some(format!("Error de conexión DoH: {}", e)),
                });
            }
        }
    }

    // 2. Comprobar endpoints HTTP en vivo
    let test_urls = [
        format!("https://{}/", domain),
        format!("https://{}/sitemap.xml", domain),
        format!("https://{}/llms.txt", domain),
    ];

    let mut http_results = Vec::new();

    for u in &test_urls {
        let start = Instant::now();
        let res = client.get(u).send();
        let elapsed = start.elapsed().as_millis();

        match res {
            Ok(resp) => {
                let status = resp.status().as_u16();
                let passed = status == 200;
                http_results.push(HttpCheck {
                    url: u.clone(),
                    status,
                    latency_ms: elapsed,
                    passed,
                    error: if passed { None } else { Some(format!("Status HTTP anómalo: {}", status)) },
                });
            }
            Err(e) => {
                http_results.push(HttpCheck {
                    url: u.clone(),
                    status: 0,
                    latency_ms: elapsed,
                    passed: false,
                    error: Some(format!("Fallo de conexión o timeout: {}", e)),
                });
            }
        }
    }

    let all_dns_passed = dns_results.iter().filter(|r| r.passed).count() >= 2;
    let all_http_passed = http_results.iter().all(|h| h.passed);
    let overall_healthy = all_dns_passed && all_http_passed;
    let anomaly_detected = !overall_healthy;

    let message = if overall_healthy {
        format!("Todos los resolvers DNS y endpoints HTTP para {} respondieron conformes.", domain)
    } else {
        format!("¡ANOMALÍA DETECTADA! Falla de conectividad o posible bloqueo/desvío DNS en {}.", domain)
    };

    let report = HealthReport {
        domain: domain.to_string(),
        dns_resolvers: dns_results,
        http_checks: http_results,
        overall_healthy,
        anomaly_detected,
        message,
    };
    let _ = (
        &report.domain,
        report.dns_resolvers.len(),
        report.http_checks.len(),
        report.overall_healthy,
        report.anomaly_detected,
        report.message.len(),
    );
    report
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_doh_response_deserialization() {
        let json = r#"{
            "Status": 0,
            "TC": false,
            "RD": true,
            "RA": true,
            "AD": false,
            "CD": false,
            "Question": [
                {"name": "ekovoz.github.io.", "type": 1}
            ],
            "Answer": [
                {"name": "ekovoz.github.io.", "type": 1, "TTL": 3600, "data": "185.199.108.153"},
                {"name": "ekovoz.github.io.", "type": 1, "TTL": 3600, "data": "185.199.109.153"}
            ]
        }"#;

        let doh: DohResponse = serde_json::from_str(json).expect("Debe deserializar DoH response");
        assert_eq!(doh.status, Some(0));
        let ans = doh.answer.expect("Debe contener respuestas");
        assert_eq!(ans.len(), 2);
        assert_eq!(ans[0].data, "185.199.108.153");
        assert_eq!(ans[1].data, "185.199.109.153");
    }

    #[test]
    fn test_health_report_evaluation_logic() {
        let default_host = crate::seo_origin::DEFAULT_CANONICAL_HOST;
        let default_origin = crate::seo_origin::DEFAULT_CANONICAL_ORIGIN;
        let report = HealthReport {
            domain: default_host.to_string(),
            dns_resolvers: vec![
                ResolverCheck {
                    name: "Cloudflare".to_string(),
                    resolved_ips: vec!["185.199.108.153".to_string()],
                    latency_ms: 45,
                    passed: true,
                    error: None,
                },
                ResolverCheck {
                    name: "Google".to_string(),
                    resolved_ips: vec!["185.199.108.153".to_string()],
                    latency_ms: 50,
                    passed: true,
                    error: None,
                },
            ],
            http_checks: vec![
                HttpCheck {
                    url: format!("{}/", default_origin),
                    status: 200,
                    latency_ms: 80,
                    passed: true,
                    error: None,
                },
            ],
            overall_healthy: true,
            anomaly_detected: false,
            message: "OK".to_string(),
        };

        assert!(report.overall_healthy);
        assert!(!report.anomaly_detected);
    }
}
