fn main() {
	//Declare variables
	let mut hp: i32 = 100;
	let attack: i32 = 40;
	let defense: i32 = 15;
	let speed: f32 = 5.0;
	let sprint: bool = true;
	
	//Actual damage
	let actual_damage: i32 = attack - defense;
	
	//HP after
	hp = (hp - actual_damage).max(0);
	
	let is_alive: bool = hp > 0;
	
	//Sprinting
	let actual_speed = if sprint 
	{
		speed * 1.5
	}
	else 
	{
		speed
	};
	
	//Print HP, speed, alive 
	println!("Display player status !\n");
	
	println!("HP: {}", hp);
	println!("Actual Speed: {}", actual_speed);
	println!("Alive: {}", is_alive);
	
	
	
	
	
	
	
	
	
	
	
	
	
	
}