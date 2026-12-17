//Struct
struct Player {
	name: String,
	hp: i32,
	mana: i32,
	damage: i32,
}

//Main
fn main() {
	let player = Player {
		name: String::from("Knight"), 
		hp: 100,
		mana: 50,
		damage: 20,
	};
	
	println!("\n==========================\n");
	println!("Name: {}", player.name);
	println!("HP: {}", player.hp);
	println!("Mana: {}", player.mana);
	println!("Damage: {}", player.damage);
	println!("\n==========================\n");
}