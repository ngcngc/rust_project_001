fn main() {
	//Declare variable
	let hp: i32 = 20;
	
	//Check player state
	let player_state = if hp <= 0 {
		"Dead"
	} else if hp <= 30 {
		"Critical"
	} else if hp <= 70 {
		"Wounded"
	} else {
		"Healthy"
	};
	
	println!("===============================\n");
	println!("Player state: {}", player_state);
	println!("\n===============================");
	
}