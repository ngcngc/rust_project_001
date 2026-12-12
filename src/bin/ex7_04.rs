//Function
fn take_damage(hp: &mut i32, damage: i32 ) {
	*hp -= damage;
	if *hp < 0 {
		*hp = 0;
	}
}

fn show_hp(hp: &i32) {
	println!("\n=======\n");
	println!("HP: {}", hp);
	println!("\n=======\n");
}

//Main
fn main() {
	//Declare variable
	let mut hp: i32 = 100;
	
	//Turn 1
	println!("************ Turn 1 **********");
	take_damage(&mut hp, 30);
	show_hp(&hp);
	
	//Turn 2
	println!("************ Turn 2 **********");
	take_damage(&mut hp, 50);
	show_hp(&hp);
	
	//Turn 3
	println!("************ Turn 3 **********");
	take_damage(&mut hp, 50);
	show_hp(&hp);
	
	
	
	
}