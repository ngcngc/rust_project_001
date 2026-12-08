fn main() {
	//Declare variable
	let player_state: i32 = 2;
	
	//Check player state
	println!("===========================\n");
	
	match player_state {
		0 => println!("Idle"),
		1 => println!("Running"),
		2 => println!("Attacking"),
		3 => println!("Jumping"),
		4 => println!("Dead"),		
		_ => println!("Unknown state"),
			
	}
	
	println!("\n===========================");
}