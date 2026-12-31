//! Print corpus parse results and kill names.

use tapscript_resonance::{corpus_partition, corpus_reports, parse_tag_line};

fn main() {
    let (parsed, total) = corpus_partition();
    println!("parsed/fixtures: {parsed}/{total}");
    for report in corpus_reports() {
        if report.parsed {
            println!("{} PARSED {}", report.name, report.detail);
        } else {
            println!(
                "{} REJECTED {} {}",
                report.name,
                report.error_name.unwrap_or("unknown"),
                report.detail
            );
        }
    }

    let kills = [
        ("K1", "[resonance: joy]"),
        ("K2", "[entropy: 1.01]"),
        ("K3", "[entropy: -0.1]"),
        ("K4", "[cadence: allegro]"),
        ("K5", "[resonance tension]"),
        ("K6", "[resonance: tension"),
        ("K7", "[entropy: high]"),
        ("K8", "[tempo: fast]"),
        ("K9", "[resonance: ]"),
    ];
    let mut refused = 0usize;
    for (id, line) in kills {
        match parse_tag_line(line, 1) {
            Ok(_) => println!("{id} FAILED-TO-REFUSE {line}"),
            Err(err) => {
                refused += 1;
                println!("{id} REFUSED {}", err.name());
            }
        }
    }
    println!("kills_refused/kills: {refused}/{}", kills.len());
}
