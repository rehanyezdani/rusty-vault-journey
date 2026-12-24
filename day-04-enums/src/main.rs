#[derive(Debug)]
enum Command {
    Put { key: String, value: String},
    Get(String),
    Delete(String),
    List,
}

#[derive(Debug)]
struct ValutEntry {
    key: String,
    value: String,
}

//option return
fn find_secret(name: &str) -> Option<String> {
    if name == "db_password" {
        Some(String::from("hunter2"))
    } else {
        None
    }
}

//result return
fn parse_port(s: &str) -> Result<u16, String> {
    match s.parse::<u16>() {
        Ok(n) if n > 0 => Ok(n),
        Ok(_) => Err(String::from("port must be > 0")),
        Err(_) => Err(format!("'{}' is not a valid port", s)),
    }
}

fn describe_command(cmd: &Command){
    match cmd {
        Command::Put { key,value} => println!("PUT {} ={}",key, value),
        Command::Get(key) => println!("GET {}", key),
        Command::Delete(key) => println!("DELETE {}", key),
        Command::List => println!("LIST all entries"),
    }
}



fn main() {
    //Enum With data

    let commands = vec![
        Command::Put {
            key: String::from("db_password"),
            value: String::from("hunter2"),
        },
        Command::Get(String::from("db_password")),
        Command::Delete(String::from("old_key")),
        Command::List,
    ];

    for cmd in &commands {
        describe_command(cmd);
    }

    //Option
    match find_secret("db_password") {
        Some(v) => println!("\nFound: {}", v),
        None => println!("\nNot found"),
    }

    if let Some(v) = find_secret("Missing") {
        println!("Found: {}", v);
    } else {
        println!("Not found");
    }

    //unwrap
    let v = find_secret("missing").unwrap_or(String::from("default"));
    println!("Found: {}", v);


    //Option meyhods
    let opt: Option<i32> = Some(5);
    println!("is_some: {}, unwrap_or: {}", opt.is_some(), opt.unwrap_or(0));
    let none: Option<i32> = None;
    println!("is_none: {}, unwrap_or: {}", none.is_none(), none.unwrap_or(0));


    //Result
    for s in ["8080", "0", "abc", "99999"] {
        match parse_port(s) {
            Ok(p) => println!("port {} valid", p),
            Err(e) => println!("error: {}", e),
        }
    }

    //match with patterns
    let n = 7;
    match n {
        1 | 2| 3 => println!("\nsmall: {}", n),
        4..=10 => println!("\nmedium: {}", n),
        _ => println!("\nlarge: {}", n),
    }

    //VaultEntry with enum
    let entry = ValutEntry {
        key: String::from("api_key"),
        value: String::from("secret123"),
    };
     let cmd = Command::Put {
        key: entry.key,
        value: entry.value,
    };
    describe_command(&cmd);

}
