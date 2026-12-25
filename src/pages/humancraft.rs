// Human craft (https://github.com/fbrunodr/humancraft): the page of its releases.
//
// The game is an application to download. Its files are kept on Google Drive, not here: this page only links to them.
// For a new release, add it at the top of RELEASES. A file with no link yet is shown as "coming soon".

use actix_web::{get, HttpResponse, Result};

struct Download { system: &'static str, link: Option<&'static str> }

struct Release { version: &'static str, downloads: &'static [Download] }

// The newest first.
const RELEASES: &[Release] = &[
    Release {
        version: "1.0",
        downloads: &[
            Download { system: "Windows", link: Some("https://drive.google.com/file/d/1rGkF3laL7suS-LnpaECbjqSxTyyNvmMQ/view") },
            Download { system: "Mac (Apple silicon)", link: Some("https://drive.google.com/file/d/19Mou-liH_MBtTzbV7O_m5n5zo7i6Lvlc/view") },
        ],
    },
];

fn releases() -> String {
    RELEASES.iter().map(|release| {
        let downloads = release.downloads.iter().map(|d| match d.link {
            Some(link) => format!("<li><a href=\"{}\">{}</a></li>", link, d.system),
            None => format!("<li>{} <small>coming soon</small></li>", d.system),
        }).collect::<String>();
        format!("<h2>Version {}</h2><ul>{}</ul>", release.version, downloads)
    }).collect()
}

#[get("/humancraft")]
pub async fn render() -> Result<HttpResponse> {
    let html = format!("<!doctype html>
<html lang=\"en\">
<head>
<meta charset=\"utf-8\" />
<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\" />
<title>Human craft</title>
<style>
body {{ margin: 0; background: #0b0f17; color: #d8dee9; font: 17px/1.6 system-ui, sans-serif; }}
main {{ max-width: 34em; margin: 0 auto; padding: 12vh 20px 40px; }}
h1 {{ margin: 0; font-weight: 600; letter-spacing: .06em; }}
h2 {{ margin: 2em 0 .4em; font-size: 1.15em; }}
ul {{ margin: 0; padding-left: 1.2em; }}
a {{ color: #9ecbff; }}
small, .note {{ color: #9aa6bd; }}
.note {{ margin-top: 3em; font-size: .88em; }}
</style>
</head>
<body><main>
<h1>Human craft</h1>
{}
<p class=\"note\">Unzip the file and open Human craft. The first time, your computer may warn that the developer is not known. On Windows, choose More info, then Run anyway. On a Mac, go to System Settings, Privacy &amp; Security, and choose Open Anyway.</p>
</main></body>
</html>", releases());
    Ok(HttpResponse::Ok().content_type("text/html; charset=utf-8").body(html))
}
