fn main() {
	//Declare variables
	let mut player_hp: i32 = 100;
	let monster_damage: i32 = 30;
	let mut turn: i32 = 1;
	
	//Processing
	loop {
		println!("---------TURN {}--------", turn);
		
		player_hp -= monster_damage;
		
		if player_hp <= 0 {
			player_hp = 0;
		}
		
		println!("HP: {}", player_hp);
		
		if player_hp == 0 {
			println!("Player Defeated !");
			break;
		}
		
		turn += 1;
	}
	
	
	
}