//Function alive
fn is_alive (hp: i32) -> bool {
	hp > 0 	
}

//Main
fn main() {
	let hp: i32 = 80;
	
	let state = is_alive(hp);
	
	println!("==================\n");
	
	println!("Alive: {}", state);
	
	println!("\n=================");
}