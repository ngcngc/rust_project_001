fn main()
{
	//Declare variables
	let hp: i32 = 75;
	let mana: i32 = 20;
	let has_potion: bool = true;
	
	let is_alive = hp > 0;
	let can_cast_spell = hp > 0 && mana >= 30;
	let can_survive = hp > 0 || has_potion;
	
	//Print all the values to the screen 
	println!("Display player status !\n");
	println!("Alive: {}", is_alive);
	println!("Cast spell: {}", can_cast_spell);
	println!("Survive: {}", can_survive);
	
	
	
	
	
	
	
}