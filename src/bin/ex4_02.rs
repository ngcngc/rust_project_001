fn main() {
	//Declare variables
	let hp: i32 = 100;
	let mana: i32 = 25;
	let required_mana: i32 = 30;
	let is_stunned: bool = false;
	
	//Check skill
	let can_use_skill =  hp > 0 && mana >= required_mana && !is_stunned;
		
	//Print skill state
	println!("================================\n");
	println!("Skill: {}", can_use_skill);
	println!("\n================================");
	
}