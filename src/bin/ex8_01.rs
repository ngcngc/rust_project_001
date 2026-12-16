//Fuction
fn show_name(name: &str) {
	println!("Name: {}", name);
}

//Main
fn main() {
	//Declare variables
	let player_name: String = String::from("Dragon Knight");
	let boss_name = "Fire Dragon";
	
	//Call function
	show_name(&player_name);
	
	show_name(boss_name);
	
	//Print
	println!("\nPrint Name: {}", player_name);
	println!("Print Name: {}", boss_name);
	
}