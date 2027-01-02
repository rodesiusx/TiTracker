//! Uses the real app the way a person does, and checks what it shows. For tests only, never shipped.
//!
//! probe first <port> <folder>   a new app: agree, type cash, add one expense in Arabic with numbers, choose navy, round buttons, a floating menu and Arabic
//! probe again <port> <folder>   after a restart: all of it must still be there
//! probe bill <port> <folder>    a bill in two days, with the notifications allowed
//! probe opened <port> <folder>  after a touch on its notification: the question of that bill is open, and it is paid
//!
//! Finger and keyboard go through adb when ANDROID is set to the density of the screen.
use serde_json::{Value, json};
use std::{env, io::{Read, Write}, net::TcpStream, process::Command, thread::sleep, time::{Duration, Instant}};
use tungstenite::{Message, WebSocket};

const NAME: &str = "قهوة 2 مع Sara 15";

struct App {
    ws: WebSocket<TcpStream>,
    n: u64,
    density: Option<f64>,
    /// Where the page starts on the screen of the phone.
    top: f64,
    folder: String,
    shots: u32,
}

fn adb(args: &[&str]) -> Vec<u8> {
    Command::new("adb").args(args).output().expect("adb").stdout
}

/// The page of the app, not the empty one that stands there for a moment before it.
fn page(port: &str) -> Option<String> {
    let mut s = TcpStream::connect(format!("127.0.0.1:{port}")).ok()?;
    s.set_read_timeout(Some(Duration::from_secs(5))).ok()?;
    write!(s, "GET /json HTTP/1.1\r\nHost: localhost:{port}\r\nConnection: close\r\n\r\n").ok()?;
    let mut text = Vec::new();
    let _ = s.read_to_end(&mut text);
    let text = String::from_utf8_lossy(&text);
    let list: Value = serde_json::from_str(&text[text.find('[')?..=text.rfind(']')?]).ok()?;
    let page = list.as_array()?.iter().find(|p| p["type"] == "page" && p["url"].as_str().is_some_and(|u| u.contains("tauri.localhost")))?;
    page["webSocketDebuggerUrl"].as_str().map(String::from)
}

/// From a line such as `RustWebView{5e1 VFEDHVC.. 0,128-1080,2337 #1}`.
fn top(views: &str) -> f64 {
    let bounds = views.split("RustWebView{").nth(1).and_then(|v| v.split('}').next()).and_then(|v| v.split(' ').find(|w| w.contains('-') && w.contains(',')));
    let y = bounds.and_then(|b| b.split(['-', ',']).nth(1)).and_then(|y| y.parse().ok()).expect("the place of the page on the screen");
    println!("the page starts at {y}");
    y
}

impl App {
    fn connect(port: &str, folder: &str) -> App {
        let start = Instant::now();
        let url = loop {
            if let Some(u) = page(port) {
                break u;
            }
            if start.elapsed() > Duration::from_secs(60) {
                picture(&format!("{folder}/00-not-open.png"), env::var("ANDROID").is_ok());
                panic!("the page did not answer");
            }
            sleep(Duration::from_millis(500));
        };
        let s = TcpStream::connect(format!("127.0.0.1:{port}")).expect("port");
        let (ws, _) = tungstenite::client(url.replace("localhost", "127.0.0.1"), s).expect("web socket");
        let density = env::var("ANDROID").ok().map(|d| d.trim().parse::<f64>().expect("density") / 160.0);
        let top = if density.is_some() { top(&String::from_utf8_lossy(&adb(&["shell", "dumpsys", "activity", "top"]))) } else { 0.0 };
        App { ws, n: 0, density, top, folder: folder.into(), shots: 0 }
    }

    fn ask(&mut self, method: &str, params: Value) -> Result<Value, String> {
        self.n += 1;
        self.ws.send(Message::text(json!({ "id": self.n, "method": method, "params": params }).to_string())).map_err(|e| e.to_string())?;
        loop {
            let Message::Text(t) = self.ws.read().map_err(|e| e.to_string())? else { continue };
            let v: Value = serde_json::from_str(&t).map_err(|e| e.to_string())?;
            if v["id"] == self.n {
                return if v["error"].is_null() { Ok(v["result"].clone()) } else { Err(v["error"].to_string()) };
            }
        }
    }

    /// The middle of the first visible match.
    fn place(&mut self, xpath: &str) -> Result<(f64, f64), String> {
        self.ask("DOM.getDocument", json!({ "depth": 0 }))?;
        let found = self.ask("DOM.performSearch", json!({ "query": xpath }))?;
        let count = found["resultCount"].as_u64().unwrap_or(0);
        if count == 0 {
            return Err("nothing found".into());
        }
        let nodes = self.ask("DOM.getSearchResults", json!({ "searchId": found["searchId"], "fromIndex": 0, "toIndex": count }))?;
        for id in nodes["nodeIds"].as_array().into_iter().flatten() {
            let _ = self.ask("DOM.scrollIntoViewIfNeeded", json!({ "nodeId": id }));
            if let Ok(b) = self.ask("DOM.getBoxModel", json!({ "nodeId": id })) {
                let at = |i: usize| b["model"]["border"][i].as_f64().unwrap_or(0.0);
                return Ok(((at(0) + at(4)) / 2.0, (at(1) + at(5)) / 2.0));
            }
        }
        Err("found, but not visible".into())
    }

    fn wait(&mut self, xpath: &str) -> (f64, f64) {
        let start = Instant::now();
        loop {
            match self.place(xpath) {
                Ok(p) => return p,
                Err(e) if start.elapsed() > Duration::from_secs(30) => {
                    self.shot("failed");
                    panic!("{xpath}: {e}");
                }
                Err(_) => sleep(Duration::from_millis(200)),
            }
        }
    }

    fn see(&mut self, xpath: &str) {
        self.wait(xpath);
        println!("ok   {xpath}");
    }

    fn touch(&mut self, xpath: &str) {
        self.wait(xpath);
        // Let a sheet or the keyboard finish moving.
        sleep(Duration::from_millis(900));
        let (x, y) = self.wait(xpath);
        match self.density {
            Some(d) => drop(adb(&["shell", "input", "tap", &(x * d).round().to_string(), &(y * d + self.top).round().to_string()])),
            None => for kind in ["mousePressed", "mouseReleased"] {
                self.ask("Input.dispatchMouseEvent", json!({ "type": kind, "x": x, "y": y, "button": "left", "clickCount": 1 })).expect("click");
            },
        }
        println!("ok   touched {xpath}");
        sleep(Duration::from_millis(700));
    }

    fn write(&mut self, text: &str) {
        if self.density.is_some() && text.is_ascii() {
            adb(&["shell", "input", "text", text]);
        } else {
            self.ask("Input.insertText", json!({ "text": text })).expect("text");
        }
        sleep(Duration::from_millis(500));
    }

    /// The finger on a button of Android itself, outside the page.
    fn touch_outside(&mut self, what: &str) {
        let start = Instant::now();
        loop {
            adb(&["shell", "uiautomator", "dump", "/sdcard/screen.xml"]);
            let screen = String::from_utf8_lossy(&adb(&["shell", "cat", "/sdcard/screen.xml"])).to_string();
            let bounds = screen.split("<node").find(|n| n.contains(what)).and_then(|n| n.split("bounds=\"").nth(1)).and_then(|b| b.split('"').next().map(String::from));
            if let Some(b) = bounds {
                let n: Vec<u32> = b.split(|c: char| !c.is_ascii_digit()).filter_map(|x| x.parse().ok()).collect();
                adb(&["shell", "input", "tap", &((n[0] + n[2]) / 2).to_string(), &((n[1] + n[3]) / 2).to_string()]);
                println!("ok   touched {what}");
                return;
            }
            assert!(start.elapsed() < Duration::from_secs(40), "{what} is not on the screen");
            sleep(Duration::from_secs(1));
        }
    }

    /// A picture of the whole screen, not only of the page.
    fn shot(&mut self, name: &str) {
        self.shots += 1;
        let file = format!("{}/{:02}-{name}.png", self.folder, self.shots);
        sleep(Duration::from_millis(1200));
        picture(&file, self.density.is_some());
    }
}

fn picture(file: &str, android: bool) {
    if android {
        std::fs::write(file, adb(&["exec-out", "screencap", "-p"])).expect("picture");
    } else if cfg!(windows) {
        let script = format!(
            "Add-Type -AssemblyName System.Windows.Forms,System.Drawing; $b=[Windows.Forms.Screen]::PrimaryScreen.Bounds; \
             $i=New-Object Drawing.Bitmap $b.Width,$b.Height; [Drawing.Graphics]::FromImage($i).CopyFromScreen(0,0,0,0,$i.Size); $i.Save('{file}')"
        );
        assert!(Command::new("powershell").args(["-NoProfile", "-Command", &script]).status().expect("powershell").success(), "picture");
    }
}

fn button(text: &str) -> String {
    format!("//button[normalize-space()='{text}']")
}
fn has(text: &str) -> String {
    format!("//body//*[contains(normalize-space(.),'{text}')]")
}
fn link(page: &str) -> String {
    format!("//a[@href='#/{page}']")
}

const AMOUNT: &str = "//dialog//input[@class='amount']";
const ADD: &str = "//button[@aria-label='Add expense' or normalize-space()='Add expense']";
const SAVE: &str = "//dialog//button[@type='submit']";

fn main() {
    let a: Vec<String> = env::args().collect();
    let [_, step, port, folder] = a.as_slice() else { panic!("probe first|again|bill|opened <port> <folder>") };
    std::fs::create_dir_all(folder).expect("folder");
    let mut app = App::connect(port, folder);
    let start = Instant::now();
    while app.ask("Runtime.evaluate", json!({ "expression": "document.readyState" })).expect("page")["result"]["value"] != "complete" {
        assert!(start.elapsed() < Duration::from_secs(60), "the page did not load");
        sleep(Duration::from_millis(200));
    }
    app.ask("DOM.enable", json!({})).expect("DOM");
    let row = format!("//main//*[contains(text(),'{NAME}')]");
    let phone = app.density.is_some();
    if step == "first" {
        app.see(&has("Before you start"));
        app.shot("agreement");
        app.touch("//input[@type='checkbox']");
        app.touch(&button("Continue"));
        app.see("//nav");
        app.shot("new");
        app.touch(&button("Type how much cash you have"));
        app.see(AMOUNT);
        if phone {
            // The keys of the app, not the keyboard of the phone.
            for key in ["3", "0", "0", "0"] {
                app.touch(&format!("//div[@class='pad']{}", button(key)));
            }
        } else {
            app.write("3000");
        }
        app.shot("cash");
        app.touch(SAVE);
        app.see("//section[@class='bal']//bdi[text()='3,000']");
        app.touch(ADD);
        app.touch(AMOUNT);
        app.write("47");
        app.touch("//dialog//input[@list='names']");
        app.write(NAME);
        app.shot("typing");
        // The name must stand above Save while the keyboard is open.
        let (name, save) = (app.wait("//dialog//input[@list='names']").1, app.wait(SAVE).1);
        assert!(name + 40.0 < save, "the name is under Save");
        app.touch(SAVE);
        app.see(&row);
        app.see("//section[@class='bal']//bdi[text()='2,953']");
        app.shot("saved");
        if phone {
            app.touch(ADD);
            app.see(AMOUNT);
            adb(&["shell", "input", "keyevent", "4"]);
            sleep(Duration::from_millis(900));
            assert!(app.place(AMOUNT).is_err(), "Back did not close the sheet");
            app.see(ADD);
        }
        app.touch(&link("settings"));
        app.touch(&button("Appearance settings"));
        app.touch(&button("Dark"));
        app.shot("appearance-dark");
        app.touch(&button("Light"));
        app.touch(&button("Navy"));
        app.see("//div[contains(@class,'app d2')]");
        app.touch("//button[contains(@class,'btn-pill')]");
        app.touch("//button[contains(@class,'menu-float')]");
        app.shot("appearance-navy");
        app.touch(&link("settings"));
        app.touch(&button("العربية"));
        app.see("//div[@dir='rtl']");
        app.shot("settings-navy-arabic");
    } else if step == "bill" {
        app.touch(&link("settings"));
        app.touch(&button("English"));
        app.see(&has("Hide the name and amount in notifications"));
        app.shot("settings");
        app.touch(&link("bills"));
        app.touch(&button("Add a bill"));
        app.touch(AMOUNT);
        app.write("249");
        app.touch("//dialog//label[span='Name']/input");
        app.write("Internet");
        // The day wheel of each system is its own, so the day is written in the field.
        app.ask("Runtime.evaluate", json!({ "expression": "(() => { const i = document.querySelector('dialog input[type=date]'), d = new Date(); d.setDate(d.getDate() + 2); i.valueAsDate = new Date(Date.UTC(d.getFullYear(), d.getMonth(), d.getDate())); i.dispatchEvent(new Event('input', { bubbles: true })); })()" })).expect("day");
        app.shot("bill");
        app.touch(SAVE);
        app.see("//main//*[contains(text(),'Internet')]");
        if phone {
            app.see(&has("To remind you of your bills while it is closed"));
            app.shot("why");
            app.touch(&button("Allow notifications"));
            app.shot("android-asks");
            app.touch_outside("permission_allow_button\"");
            sleep(Duration::from_secs(2));
            assert!(app.place(&button("Allow notifications")).is_err(), "it still asks");
        }
        app.shot("bills");
    } else if step == "opened" {
        app.see("//dialog//p[contains(.,'Internet') and contains(.,'Did you pay it?')]");
        app.shot("question");
        app.touch("//dialog//button[normalize-space()='I paid it']");
        app.see("//main//*[contains(@class,'ok')]//*[contains(text(),'Internet')]");
        app.shot("paid");
    } else {
        app.see(&row);
        app.see("//div[contains(@class,'app d2') and contains(@class,'btn-pill') and contains(@class,'menu-float') and @dir='rtl']");
        app.see("//section[@class='bal']//bdi[text()='2,953']");
        assert!(app.place("//*[contains(@class,'agreement')]").is_err(), "the agreement came back");
        app.shot("after-restart");
        app.touch(&link("bills"));
        app.see("//section[contains(@class,'cal')]");
        app.shot("bills");
        // Search finds it by the Arabic word, typed without its marks.
        app.touch(&link("all"));
        app.touch("//input[@type='search']");
        app.write("قهوه");
        app.see(&row);
        app.shot("search");
    }
    println!("all good: {step}");
}
