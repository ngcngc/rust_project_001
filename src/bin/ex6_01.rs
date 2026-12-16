
	//Function damage
	fn calculate_damage (attack: i32, defense: i32 ) -> i32 {
		let damage = attack - defense;
		if damage < 0 {
			0
		} else {
			damage
		}
	}
	
	//Main
	fn main() {
		
		let attack: i32 = 80;
		let defense: i32 = 30;
		
		let damage = calculate_damage(attack, defense);
		
		println!("==================\n");
		println!("Damage: {}", damage);
		println!("\n==================");
	}
	
	
	
	
	
	
	
	
	
