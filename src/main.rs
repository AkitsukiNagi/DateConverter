use std::{
    collections::HashMap,
    io::{self, Write},
    sync::LazyLock,
};

static ZODIACS: LazyLock<HashMap<u8, &'static str>> = LazyLock::new(|| {
    HashMap::from([
        (1, "鼠"),
        (2, "牛"),
        (3, "虎"),
        (4, "兔"),
        (5, "龍"),
        (6, "蛇"),
        (7, "馬"),
        (8, "羊"),
        (9, "猴"),
        (10, "雞"),
        (11, "狗"),
        (0, "豬"),
    ])
});

static STEMS: LazyLock<HashMap<u8, &'static str>> = LazyLock::new(|| {
    HashMap::from([
        (1, "甲"),
        (2, "乙"),
        (3, "丙"),
        (4, "丁"),
        (5, "戊"),
        (6, "己"),
        (7, "庚"),
        (8, "辛"),
        (9, "壬"),
        (0, "癸"),
    ])
});

static BRANCHES: LazyLock<HashMap<u8, &'static str>> = LazyLock::new(|| {
    HashMap::from([
        (1, "子"),
        (2, "丑"),
        (3, "寅"),
        (4, "卯"),
        (5, "辰"),
        (6, "巳"),
        (7, "午"),
        (8, "未"),
        (9, "申"),
        (10, "酉"),
        (11, "戌"),
        (0, "亥"),
    ])
});

fn get_zodiac(year: i16) -> Option<String> {
    let m = ((year - 3) % 12) as u8;

    match ZODIACS.get(&m) {
        Some(z) => Some(z.to_string()),
        None => None,
    }
}

fn get_roc(year: i16) -> String {
    let roc = year - 1911;
    if roc > 0 {
        format!("民國 {} 年", roc)
    } else {
        format!("民前 {} 年", roc.abs() + 1)
    }
}

fn get_sexagenary(year: i16) -> String {
    let stem = match STEMS.get(&(((year - 3) % 10) as u8)) {
        Some(s) => s.to_string(),
        None => String::new(),
    };

    let branch: String = match BRANCHES.get(&(((year - 3) % 12) as u8)) {
        Some(b) => b.to_string(),
        None => String::new(),
    };

    format!("歲次{}{}", stem, branch)
}

fn main() {
    loop {
        print!("請輸入西元年份：");
        io::stdout().flush().expect("Unable to flush the output.");
        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");

        input = input.trim().to_string();
        if input.is_empty() || input == "exit" {
            break;
        }

        let year: i16 = input.parse().expect("Failed to parse the CE year.");
        let zodiac = match get_zodiac(year) {
            Some(z) => z,
            None => String::new(),
        };

        println!();
        println!("{} ({}年)\n{}", get_roc(year), zodiac, get_sexagenary(year));
        println!();
    }
}
