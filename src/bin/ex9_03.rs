//Struct
struct Player {
	name: String,
	hp: i32,
	mana: i32,
	damage: i32,
}

//impl 
impl Player {
	fn new(name: String) -> Player {
		Player {
			name,
			hp: 100,
			mana: 50,
			damage: 20,
		}
	}
	
	fn show_status(&self) {
		println!("\n==========================\n");
		println!("Name: {}", self.name);
		println!("HP: {}", self.hp);
		println!("Mana: {}", self.mana);
		println!("Damage: {}", self.damage);
		println!("\n==========================\n");
	}
	
}
//Main
fn main() {
	let player = Player::new(String::from("Knight"));
	
	player.show_status();
	
	
	
	
	
	
	
	
	
	
}


