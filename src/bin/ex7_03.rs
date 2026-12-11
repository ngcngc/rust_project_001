//Function
fn take_damage(hp: &mut i32, damage: i32)  {
	*hp -= damage;	
	if *hp < 0 {
        *hp = 0;
    }
}




//Main
fn main() {
	//Declare variables
	let mut player_hp: i32 = 100;
	println!("=============================\n");
	//Turn 1
	take_damage(&mut player_hp, 30);
	println!("Turn 1:\nHP: {}", player_hp);
	
	println!("=============");
	
	//turn 2
	take_damage(&mut player_hp, 50);
	println!("Turn 2:\nHP: {}", player_hp);
	
	println!("\n===========================");
	
}