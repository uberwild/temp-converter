use std::io;

fn main() {
	let input = read_input_line("Enter a temperature value:");

	let value: f64 = match input.parse() {
		Ok(num) => num,
		Err(_) => {
			println!("Not a valid number");
			return;
		}
	};

	let unit = read_input_line("Convert to (c)elsius or (f)ahrenheit?");

	match unit.as_str() {
		"c" => {
			let c = fahrenheit_to_celsius(value);
			println!("{value}°F = {c:.2}°C");
		}
		"f" => {
			let f = celsius_to_fahrenheit(value);
			println!("{value}°C = {f:.2}°F");
		}
		_ => {
      println!("Unknown unit. Use 'c' or 'f'.");
    }
	}

}

fn read_input_line(msg: &str) -> String {
	println!("{msg}");

	let mut input = String::new();
	
	io::stdin()
	.read_line(&mut input)
	.expect("Failed to read input");

	input.trim().to_string()
}

fn fahrenheit_to_celsius(f: f64) -> f64 {
    (f - 32.0) * 5.0 / 9.0
}

fn celsius_to_fahrenheit(c: f64) -> f64 {
    c * 9.0 / 5.0 + 32.0
}