fn main()
{
	//Declare player variables
	let hp: i32 = 100;
	let level: u32 = 5;
	let sympathy: i8 = -2;
	let age: u8 = 17;
	let speed: f32= 5.1;
	let armor: f64 = 50.2;
	let alive: bool = true;
	let rank: char ='S';
	let race: &str = "Assasin";
	let name: String = String::from("Knight");
	
	//Current Player Info
	println!("==================================");
	println!("      Current Player Info");
	println!("==================================");
	println!();
	
	println!("Name: {}", name);
	println!("HP: {}", hp);
	println!("Level: {}", level);
	println!("Sympathy: {}", sympathy);
	println!("Age: {}", age);
	println!("Speed: {}", speed);
	println!("Armor: {}", armor);
	println!("Alive: {}", alive);
	println!("Rank: {}", rank);
	println!("Race: {}", race);
	
	
}