//Struct
struct Player {
	name: String,
	hp: i32,
	
}
impl Player {
	fn take_damage(&mut self, damage: i32) {
		self.hp -= damage;
		
		if self.hp < 0 {
			self.hp = 0;
		}
	}
	
	fn heal(&mut self, amount: i32) {
		self.hp += amount;
		
		if self.hp > 100 {
			self.hp = 100;
		}
	}
	
	fn show_status(&self) {
		println!("\n============================\n");
		println!("Name: {}", self.name);
		println!("HP: {}", self.hp);
		println!("\n===========================\n");
	}
	
}


//Main
fn main() {
	let mut player = Player {
		name: String::from("Knight"),
		hp: 100,
		
	};
	
	
	player.take_damage(40);
	player.show_status();
	
	player.heal(20);
	player.show_status();
	
}