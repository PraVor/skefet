use crossterm::{
    cursor,
    event::{self, Event, KeyCode},
    execute,
    style::{self, Color, Print, SetAttribute, SetForegroundColor},
    terminal::{self, EnterAlternateScreen, LeaveAlternateScreen},
};
use rand::Rng;
use std::env;
use std::io::{stdout, Write};
use std::process::Command;
use std::time::Duration;
use sysinfo::System;

// --- ФУНКЦИИ СБОРА ДАННЫХ (КРОССПЛАТФОРМЕННЫЕ) ---

// 1. Получение GPU
fn get_gpu_info() -> String {
    if cfg!(target_os = "windows") {
        // Windows: Используем WMIC
        let output = Command::new("wmic")
            .args(&["path", "win32_videocontroller", "get", "name"])
            .output();

        match output {
            Ok(o) => {
                let text = String::from_utf8_lossy(&o.stdout);
                // Фильтруем вывод WMIC
                text.lines()
                    .map(|l| l.trim())
                    .filter(|l| !l.is_empty() && *l != "Name")
                    .collect::<Vec<&str>>()
                    .join(", ")
            },
            Err(_) => "Unknown GPU".to_string(),
        }
    } else {
        // Linux: Используем lspci
        let output = Command::new("sh")
            .arg("-c")
            .arg("lspci | grep -i vga | cut -d ':' -f3 | head -n 1")
            .output();
        
        match output {
            Ok(o) => {
                let s = String::from_utf8_lossy(&o.stdout).trim().to_string();
                if s.is_empty() { "Unknown GPU".to_string() } else { s }
            },
            Err(_) => "Unknown GPU".to_string(),
        }
    }
}

// 2. Количество пакетов
fn get_packages_count() -> String {
    if cfg!(target_os = "windows") {
        return "N/A (Windows)".to_string();
    }
    // Linux (Debian/Ubuntu)
    let output = Command::new("sh")
        .arg("-c")
        .arg("dpkg-query -f '${binary:Package}\n' -W | wc -l")
        .output();

    match output {
        Ok(o) => String::from_utf8_lossy(&o.stdout).trim().to_string(),
        Err(_) => "Unknown".to_string(),
    }
}

// 3. Тема оформления
fn get_theme_info(key: &str) -> String {
    if cfg!(target_os = "windows") {
        return "Windows Default".to_string();
    }
    let output = Command::new("gsettings")
        .arg("get")
        .arg("org.gnome.desktop.interface")
        .arg(key)
        .output();

    match output {
        Ok(o) => String::from_utf8_lossy(&o.stdout).trim().replace("'", ""),
        Err(_) => "Unknown".to_string(),
    }
}

// 4. Desktop Environment
fn get_de() -> String {
    if cfg!(target_os = "windows") {
        return "Explorer".to_string();
    }
    env::var("XDG_CURRENT_DESKTOP")
        .or_else(|_| env::var("DESKTOP_SESSION"))
        .unwrap_or_else(|_| "Unknown".to_string())
}

// 5. Оболочка (Shell)
fn get_shell() -> String {
    // На Windows переменная SHELL часто отсутствует, есть COMSPEC
    let path = env::var("SHELL").or_else(|_| env::var("COMSPEC")).unwrap_or("Unknown".to_string());
    // Берем только имя файла (bash, zsh, cmd.exe)
    std::path::Path::new(&path)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(&path)
        .to_string()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut sys = System::new_all();
    sys.refresh_all();

    // --- СБОР ВСЕХ ДАННЫХ ---
    let username = whoami::username();
    let hostname = System::host_name().unwrap_or("localhost".to_string());
    let title = format!("{}@{}", username, hostname);
    let separator = "-".repeat(title.len());

    let os_name = System::name().unwrap_or("OS".to_string());
    // На Windows Kernel version иногда выглядит странно, но sysinfo это хендлит
    let kernel = System::kernel_version().unwrap_or("unknown".to_string());
    
    let up_sec = System::uptime();
    let uptime = format!("{}h {}m", up_sec / 3600, (up_sec % 3600) / 60);

    let shell = get_shell();

    let cpu = sys.cpus().first().map(|c| c.brand().trim().to_string()).unwrap_or("Unknown CPU".to_string());
    let used_mem = sys.used_memory() as f64 / 1024.0 / 1024.0 / 1024.0;
    let total_mem = sys.total_memory() as f64 / 1024.0 / 1024.0 / 1024.0;
    let memory = format!("{:.1} / {:.1} GiB", used_mem, total_mem);
    
    // Вызов наших умных функций
    let gpu = get_gpu_info();
    let packages = get_packages_count();
    let de = get_de();
    let theme = get_theme_info("gtk-theme");
    let icons = get_theme_info("icon-theme");
    let terminal = env::var("TERM").unwrap_or("Unknown".to_string());

    // Данные для вывода
    let data = vec![
        ("OS", os_name),
        ("Kernel", kernel),
        ("Uptime", uptime),
        ("Packages", packages),
        ("Shell", shell),
        ("DE", de),
        ("Theme", theme),
        ("Icons", icons),
        ("Terminal", terminal),
        ("CPU", cpu),
        ("GPU", gpu),
        ("Memory", memory),
    ];

    // --- ЕЛКА ---
    let tree_art = vec![
        r"                                                 ",
        r"                       O                         ",
        r"                      ***                        ",
        r"                     **O**                       ",
        r"                    *******                      ",
        r"                   *********                     ",
        r"                  ***********                    ",
        r"                   ******o**                     ",
        r"                  ***********                    ",
        r"                 ****o********                   ",
        r"                ***************                  ",
        r"               ****o***o********                 ",
        r"              *******************                ",
        r"            ***********************              ",
        r"               *****O***********                 ",
        r"              **********o********                ",
        r"             ****************o****               ",
        r"            **O********************              ",
        r"           ***********o********O****             ",
        r"         *****************************           ",
        r"             *********************               ",
        r"            ***o*******************              ",
        r"           ***********o*******o*****             ",
        r"          ***************************            ",
        r"         ***********************O*****           ",
        r"        ***O***************************          ",
        r"      ***********************************        ",
        r"           *************************             ",
        r"          *******o********o**********            ",
        r"         *****************************           ",
        r"        **************o****************          ",
        r"       *************************O*******         ",
        r"      *****O*****************************        ",
        r"    **************o************************      ",
        r"          ***************************            ",
        r"         *************o***************           ",
        r"        ***********o*******************          ",
        r"       **************************O******         ",
        r"      ***o******************O************        ",
        r"    ***o***********o****************o******      ",
        r"                      ###                        ",
        r"                      ###                        ",
        r"                      ###                        ",
        r"                  ###########                    ",
        r"                  ###########                    ",
    ];

    let mut stdout = stdout();
    
    // Входим в "Alternate Screen" (чтобы не спамить в историю терминала)
    execute!(stdout, EnterAlternateScreen, cursor::Hide)?;

    // --- ОТРИСОВКА ТЕКСТА (ОДИН РАЗ ДО ЦИКЛА) ---
    // Вычисляем вертикальный отступ для центровки
    let offset_y = (tree_art.len() as isize - (data.len() as isize + 2)) / 2;
    // Отступ слева (ширина елки + немного места)
    let text_x_pos = 55; 

    for i in 0..data.len() + 2 {
        let text_row_index = i as isize + offset_y;
        
        if text_row_index >= 0 {
            execute!(stdout, cursor::MoveTo(text_x_pos, text_row_index as u16))?;
            
            if i == 0 {
                // User@Host
                execute!(stdout, SetAttribute(crossterm::style::Attribute::Bold), SetForegroundColor(Color::Red))?;
                print!("{}", title);
                execute!(stdout, SetAttribute(crossterm::style::Attribute::Reset))?;
            } else if i == 1 {
                // Separator
                execute!(stdout, SetForegroundColor(Color::White))?;
                print!("{}", separator);
            } else {
                // Info Lines
                let (key, val) = &data[i - 2];
                execute!(stdout, SetForegroundColor(Color::Red))?; 
                print!("{}: ", key);
                execute!(stdout, SetForegroundColor(Color::White))?; 
                print!("{}", val);
            }
        }
    }

    // --- ЦИКЛ АНИМАЦИИ (Только елка) ---
    loop {
        // Выход на q или ESC
        if event::poll(Duration::from_millis(50))? {
            if let Event::Key(key) = event::read()? {
                if key.code == KeyCode::Char('q') || key.code == KeyCode::Esc {
                    break;
                }
            }
        }

        for (i, line) in tree_art.iter().enumerate() {
            // Перемещаем курсор в начало строки елки (x=0)
            execute!(stdout, cursor::MoveTo(0, i as u16))?; 
            
            // Рисуем символы. НЕ ОЧИЩАЕМ СТРОКУ, чтобы не стереть текст справа!
            for char in line.chars() {
                match char {
                    '*' => { execute!(stdout, SetForegroundColor(Color::Green), Print(char))?; }
                    '#' => { execute!(stdout, SetForegroundColor(Color::DarkYellow), Print(char))?; }
                    'O' | 'o' => { 
                        // Мигающие огоньки
                        let colors = [Color::Red, Color::Blue, Color::Magenta, Color::Cyan, Color::Yellow, Color::White];
                        let rnd = colors[rand::thread_rng().gen_range(0..colors.len())];
                        execute!(stdout, SetForegroundColor(rnd), Print(char))?; 
                    }
                    _ => { 
                        // Пробелы
                        execute!(stdout, SetForegroundColor(Color::Reset), Print(char))?; 
                    }
                }
            }
        }

        stdout.flush()?;
        // Скорость анимации
        std::thread::sleep(Duration::from_millis(200));
    }

    // Восстанавливаем терминал при выходе
    execute!(stdout, LeaveAlternateScreen, cursor::Show)?;
    Ok(())
}