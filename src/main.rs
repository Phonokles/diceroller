use std::env;
use std::io::stdout;

use ratatui::crossterm::event::{
    self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, MouseButton, MouseEventKind,
};
use ratatui::crossterm::execute;
use ratatui::layout::{Constraint, Flex, Layout, Position, Rect};
use ratatui::style::{Color, Stylize};
use ratatui::widgets::{Block, Clear, Paragraph};
use std::fs;
use std::thread;
use std::time::Duration;


const ZIFFERN: [[&str; 5]; 10] = [
    ["###", "# #", "# #", "# #", "###"],
    [" # ", "## ", " # ", " # ", "###"],
    ["###", "  #", "###", "#  ", "###"],
    ["###", "  #", "###", "  #", "###"],
    ["# #", "# #", "###", "  #", "  #"],
    ["###", "#  ", "###", "  #", "###"],
    ["###", "#  ", "###", "# #", "###"],
    ["###", "  #", "  #", "  #", "  #"],
    ["###", "# #", "###", "# #", "###"],
    ["###", "# #", "###", "  #", "###"],
];

fn gross(zahl: i32, s: usize) -> String {
    let mut text = String::new();
    let ziffern = zahl.to_string();
    for zeile in 0..5 {
        let mut reihe = String::new();
        for ziffer in ziffern.chars() {
            let nummer = ziffer.to_digit(10).unwrap() as usize;
            for pixel in ZIFFERN[nummer][zeile].chars() {
                let zeichen = if pixel == '#' { "█" } else { " " };
                reihe.push_str(&zeichen.repeat(s * 2));
            }
            reihe.push_str(&" ".repeat(s * 2));
        }
        reihe.truncate(reihe.len() - s * 2);
        for _ in 0..s {
            text.push_str(&reihe);
            text.push('\n');
        }
    }
    text
}

struct Wurf {
    wuerfel: i32,
    zahl: i32,
}
struct Modell {
    punkte: Vec<[f64; 3]>,
    dreiecke: Vec<[usize; 3]>,
}

fn laden(pfad: &str) -> Modell {
    let text = fs::read_to_string(pfad).unwrap();
    let mut punkte = Vec::new();
    let mut dreiecke = Vec::new();

    for zeile in text.lines() {
        let teile: Vec<&str> = zeile.split_whitespace().collect();
        if teile.is_empty() {
            continue;
        }
        if teile[0] == "v" {
            let x: f64 = teile[1].parse().unwrap();
            let y: f64 = teile[2].parse().unwrap();
            let z: f64 = teile[3].parse().unwrap();
            punkte.push([x, y, z]);
        }
        if teile[0] == "f" {
            let mut ecken = Vec::new();
            for teil in &teile[1..] {
                let nummer: usize = teil.split('/').next().unwrap().parse().unwrap();
                ecken.push(nummer - 1);
            }
            for i in 1..ecken.len() - 1 {
                dreiecke.push([ecken[0], ecken[i], ecken[i + 1]]);
            }
        }
    }

    Modell { punkte, dreiecke }
}
fn drehen(p:[f64; 3], a: f64, b: f64) -> [f64;3]{
    let x = p[0] * a.cos() + p[2] * a.sin();
    let z = -p[0] * a.sin() + p[2] * a.cos();
    let y = p[1] * b.cos() -z * b.sin();
    let z = p[1] * b.sin() +z * b.cos();
    [x, y, z]
}
fn punktwolke(modell: &Modell, breite: usize, hoehe: usize,a: f64, b: f64) -> String{
    let mut min = [f64::MAX; 3];
    let mut max = [f64::MIN; 3];
    for p in &modell.punkte {
        for a in 0..3 {
            min[a] = min[a].min(p[a]);
            max[a] = max[a].max(p[a]);
        }
    }
    let mitte = [
        (min[0] + max[0]) / 2.0,
        (min[1] + max[1]) / 2.0,
        (min[2] + max[2]) / 2.0,
    ];
    let groesste = (max[0] - min[0]).max(max[1] - min[1]).max(max[2] - min[2]);
    let mass = (hoehe as f64 - 1.0) / groesste;

    let mut bild = vec![vec![' '; breite]; hoehe];
    for p in &modell.punkte {
        let verschoben = [p[0] - mitte[0], p[1] - mitte[1], p[2] - mitte[2]];
        let q = drehen(verschoben, a, b);
        let x = q[0] * mass * 2.0 + breite as f64 / 2.0;
        let y = -q[1] * mass + hoehe as f64 / 2.0;
        if x >= 0.0 && y >= 0.0 && (x as usize) < breite && (y as usize) < hoehe {
            bild[y as usize][x as usize] = '#';
        }
    }

    let mut text = String::new();
    for zeile in bild {
        for zeichen in zeile {
            text.push(zeichen);
        }
        text.push('\n');
    }
    text
}
fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() == 3 && args[1] == "--modell" {
    let modell = laden(&args[2]);
    println!("punkte: {}", modell.punkte.len());
    println!("dreiecke: {}", modell.dreiecke.len());
    print!("\x1b[2J");
    let mut winkel = 0.0;
    loop{
        print!("\x1b[H{}", punktwolke(&modell, 60, 25, winkel, winkel * 0.7));
        winkel += 0.05;
        thread::sleep(Duration::from_millis(30));
    }
    }
    if args.len() == 1 {
        tui();
    } else {
        cli(args);
    }
}
fn tui() {
    let mut terminal = ratatui::init();
    let wuerfel = [4, 6, 8, 10, 12, 20, 100];
    execute!(stdout(), EnableMouseCapture).unwrap();
    let mut gewaehlt: i32 = 1;
    let mut dock_felder = [Rect::default(); 7];
    let mut anzahl_bereich = Rect::default();
    let mut ergebnisse: Vec<Wurf> = Vec::new();
    let mut menue_offen = false;
    let mut grosse_zahlen = true;
    let mut knopf_bereich = Rect::default();
    let mut ergebnis_bereich = Rect::default();
    let mut scroll: usize = 0;
    let mut max_scroll: usize = 0;

    loop {
        terminal
            .draw(|frame| {
                let [oben, dock] = Layout::vertical([Constraint::Min(0), Constraint::Length(7)])
                    .areas(frame.area());
                let [mitte, seite] =
                    Layout::horizontal([Constraint::Min(0), Constraint::Length(12)]).areas(oben);

                anzahl_bereich = seite;
                ergebnis_bereich = mitte;
                max_scroll = 0;

                let mut summe = 0;
                let mut stellen = 1;
                for wurf in &ergebnisse {
                    summe += wurf.zahl;
                    let laenge = wurf.zahl.to_string().len();
                    if laenge > stellen {
                        stellen = laenge;
                    }
                }
                let rahmen = Block::bordered().title(format!("ergebnisse  summe: {}", summe));
                let innen = rahmen.inner(mitte);
                frame.render_widget(rahmen, mitte);

                let anzahl = ergebnisse.len();
                if !grosse_zahlen {
                    frame.render_widget(Paragraph::new("3d wuerfel kommen noch").centered(), innen);
                } else if anzahl > 0 {
                    let form = (innen.width as f64 / innen.height as f64) / (stellen as f64 * 1.6);
                    let mut spalten =
                        ((anzahl as f64 * form).sqrt().ceil() as usize).clamp(1, anzahl);
                    let mut reihen = anzahl.div_ceil(spalten);

                    let mut zelle_breite = innen.width / spalten as u16;
                    let mut zelle_hoehe = innen.height / reihen as u16;

                    let s_breite = (zelle_breite as f64 * 0.75 / (stellen * 8 - 2) as f64) as usize;
                    let s_hoehe = (zelle_hoehe as f64 * 0.75 / 5.0) as usize;
                    let mut s = s_breite.min(s_hoehe);
                    let mut erste_reihe = 0;

                    if s == 0 {
                        s = 1;
                        zelle_breite = stellen as u16 * 8;
                        zelle_hoehe = 6;
                        spalten = ((innen.width / zelle_breite) as usize).clamp(1, anzahl);
                        let alle_reihen = anzahl.div_ceil(spalten);
                        let passen = ((innen.height / zelle_hoehe) as usize).max(1);
                        reihen = alle_reihen.min(passen);
                        max_scroll = alle_reihen - reihen;
                        erste_reihe = scroll.min(max_scroll);
                    }
                    let zahl_hoehe = 5 * s as u16;
                    let zeilen = Layout::vertical(vec![Constraint::Length(zelle_hoehe); reihen])
                        .flex(Flex::Center)
                        .split(innen);

                    for r in 0..reihen {
                        let start = (r + erste_reihe) * spalten;
                        let ende = (start + spalten).min(anzahl);
                        let zellen = Layout::horizontal(vec![
                            Constraint::Length(zelle_breite);
                            ende - start
                        ])
                        .flex(Flex::Center)
                        .split(zeilen[r]);

                        for k in start..ende {
                            let zelle = zellen[k - start];
                            let luecke = (zelle.height - zahl_hoehe.min(zelle.height)) / 2;
                            let ziel = Rect::new(
                                zelle.x,
                                zelle.y + luecke,
                                zelle.width,
                                zahl_hoehe.min(zelle.height),
                            );
                            frame.render_widget(
                                Paragraph::new(gross(ergebnisse[k].zahl, s)).centered(),
                                ziel,
                            );
                        }
                    }
                }

                let rahmen = Block::bordered().title("anzahl");
                let innen = rahmen.inner(seite);
                frame.render_widget(rahmen, seite);

                let felder: [_; 7] = Layout::vertical([Constraint::Fill(1); 7]).areas(innen);
                for i in 0..7 {
                    let zahl = gewaehlt + i as i32 - 3;
                    if zahl < 1 {
                        continue;
                    }
                    let mut text = Paragraph::new(zahl.to_string()).centered();
                    if i == 3 {
                        text = text.bold();
                    }
                    frame.render_widget(text, felder[i]);
                }

                let rahmen = Block::bordered().title("dock");
                let innen = rahmen.inner(dock);
                frame.render_widget(rahmen, dock);

                let felder: [_; 7] = Layout::horizontal([Constraint::Fill(1); 7]).areas(innen);
                for i in 0..7 {
                    let zahl = Paragraph::new(wuerfel[i].to_string()).centered();
                    frame.render_widget(zahl, felder[i]);
                }
                dock_felder = felder;

                if menue_offen {
                    frame.render_widget(Clear, frame.area());
                    frame.render_widget(Block::new().bg(Color::Rgb(0, 0, 0)), frame.area());

                    let [streifen] = Layout::vertical([Constraint::Length(3)])
                        .flex(Flex::Center)
                        .areas(frame.area());
                    let [knopf] = Layout::horizontal([Constraint::Length(20)])
                        .flex(Flex::Center)
                        .areas(streifen);
                    knopf_bereich = knopf;

                    let text = if grosse_zahlen {
                        "grosse zahlen"
                    } else {
                        "3d wuerfel"
                    };
                    let button = Paragraph::new(text)
                        .centered()
                        .block(Block::bordered().title("anzeige"));
                    frame.render_widget(button, knopf);
                }
            })
            .unwrap();

        match event::read().unwrap() {
            Event::Key(taste) => {
                if taste.code == KeyCode::Char('q') {
                    break;
                }
                if taste.code == KeyCode::Char('s') {
                    menue_offen = !menue_offen;
                }
            }
            Event::Mouse(maus) if menue_offen => {
                let wo = Position::new(maus.column, maus.row);
                if maus.kind == MouseEventKind::Down(MouseButton::Left)
                    && knopf_bereich.contains(wo)
                {
                    grosse_zahlen = !grosse_zahlen;
                }
            }
            Event::Mouse(maus) => {
                let wo = Position::new(maus.column, maus.row);
                if maus.kind == MouseEventKind::ScrollDown && anzahl_bereich.contains(wo) {
                    gewaehlt += 1;
                }
                if maus.kind == MouseEventKind::ScrollUp
                    && gewaehlt > 1
                    && anzahl_bereich.contains(wo)
                {
                    gewaehlt -= 1;
                }
                if maus.kind == MouseEventKind::ScrollDown
                    && scroll < max_scroll
                    && ergebnis_bereich.contains(wo)
                {
                    scroll += 1;
                }
                if maus.kind == MouseEventKind::ScrollUp
                    && scroll > 0
                    && ergebnis_bereich.contains(wo)
                {
                    scroll -= 1;
                }
                if maus.kind == MouseEventKind::Down(MouseButton::Left) {
                    for i in 0..7 {
                        if dock_felder[i].contains(wo) {
                            for _ in 0..gewaehlt {
                                let zahl = rand::random_range(1..=wuerfel[i]);
                                ergebnisse.push(Wurf {
                                    wuerfel: wuerfel[i],
                                    zahl: zahl,
                                });
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }

    execute!(stdout(), DisableMouseCapture).unwrap();
    ratatui::restore();
}

fn cli(args: Vec<String>) {
    let wuerfel = &args[1];
    let anzahl: u32 = args[2].parse().unwrap();
    let seiten: u32 = match wuerfel.as_str() {
        "--d4" => 4,
        "--d6" => 6,
        "--d8" => 8,
        "--d10" => 10,
        "--d12" => 12,
        "--d20" => 20,
        "--d100" => 100,
        _ => {
            println!("not existing");
            return;
        }
    };

    println!("Würfel: {}", wuerfel);
    println!("Anzahl: {}", anzahl);

    for _ in 0..anzahl {
        let wurf: u32 = rand::random_range(1..=seiten);
        println!("{}", wurf)
    }
}