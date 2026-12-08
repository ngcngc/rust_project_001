fn main() {
	//Declare player variables
	let mut hp: i32 = 150;
	const MAX_HP: i32 = 150;
	let level: u32 = 5;
	let speed: f64 = 300.0;
	let damage: i32 = 35;
	
	//HP before
	println!("HP BEFORE: {}", hp);
	//Taken damage 
	hp -= damage;
	
	//HP after
	println!("HP AFTER: {}/{}", hp, MAX_HP);
	
	//Current Player Info
	println!("===============================");
	println!("		Current Player Info");
	println!("===============================");
	println!();
	
	println!("HP: {}", hp);
	println!("Level: {}", level);
	println!("Speed: {}", speed);
	println!("Damage: {}", damage);
	println!();
	
	println!("===============================");
	
}