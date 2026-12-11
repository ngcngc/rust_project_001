
//Function
fn show_player(name: &str) {
	println!("Name: {}", name);	
}

//Main
fn main() {
	let player_name: String = String::from("Knight");
	
	println!("===========================\n");
	show_player(&player_name);
	
	println!("\nVariable_Name: {}", player_name);
	
	println!("\n===========================");
}	
	
	
	
	
	
	
	
	
