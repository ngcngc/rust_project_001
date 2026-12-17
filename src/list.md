# List Exercise

## ex1_01
```text
Modify the program to print:

**************************
   RUST GAME DEV
**************************
Student: Sam's Student
Goal: Build a 2D Game
Language: Rust
Engine: None
***************************
```

## ex1_02

```text
Write a program that declares:

- player_hp = 100
- player_level = 1
- player_speed = 5.0
- player_name = a character name of your choice
Then print all the values to the screen.
```

## ex2_01

```text
Variable Master
Create 10 variables covering all the data types you have learned:
- i32
- u32
- i8
- u8
- f32
- f64
- bool
- char
- &str
- String
Print them all to the terminal.
```

## ex2_02

```text
Player Damage Simulator
Initialize:
- HP = 150
- Max HP = 150
- Level = 5
- Speed = 300.0
- Damage = 35
Requirements:

1.Declare the correct data types.
2.HP must be mutable.
3.Subtract damage from HP.
4.Print HP before and after taking damage.
5.Create a Max HP constant.
6.Print the character's info nicely, just like in the previous exercise.
```

### ex2_03
```text 
Shadowing Challenge 

Write a program:
1.Initially, damage = 10.
2.Shadow to increase damage to 15.
3.Shadow again to increase damage to 30.
4.Print the value after each shadowing.
Requirements: Do not use mut. Must use true shadowing.
```
### ex2_04
```text
Mini Challenge — Player Combat v2

Suppose a character has:
. Max HP = 150
. Initial HP = 150
. Enemy Damage = 35
. Player Defense = 10
Requirements:
1-Declare MAX_HP using const.
2-Declare hp using let mut.
3-Declare damage and defense without mut.
4-Calculate actual damage taken = Damage - Defense.
5-Subtract the actual damage taken from HP.
Print HP before and after taking damage.
```
### ex3_01
```text
Damage Calculator

Declare:
attack = 80
defense = 25
damage_multiplier = 2
Calculate the damage after applying the multiplier and subtracting defense.

Expected output: 135.
```
### ex3_02
```text
Player Status

Declare:
-hp = 75
-mana = 20
-has_potion = true

Create three Boolean variables:
-is_alive: HP is greater than 0.
-can_cast_spell: HP is greater than 0 and Mana is at least 30.
-can_survive: HP is greater than 0 or the player has a potion.

Print all three results to the screen.
```
### ex3_03
```text
Movement Calculator

A character has:
-Movement speed speed = 5.0.
-Movement time time = 3.0.
-Sprint multiplier sprint_multiplier = 1.5.

Calculate the distance traveled while sprinting.
Formula:distance = speed × sprint_multiplier × time

Expected output: 22.5.
```
### ex3_04
```text
Mini Challenge – Player Movement & Combat

Write a program with the following variables:

let mut hp: i32 = 100;
let attack: i32 = 40;
let defense: i32 = 15;
let speed: f32 = 5.0;
let sprint: bool = true;

Requirements:
-Calculate the actual damage as attack - defense.
-Subtract the damage from hp using the -= operator.
-If sprint is true, multiply speed by 1.5.
-Create a Boolean variable is_alive to check if HP is greater than 0.

Print the character's HP, speed, and alive status.
```
### ex4_01
```text
HP Status Checker

Declare:
let hp: i32 = 20;

Classification rules:
-HP less than or equal to 0: Dead
-HP from 1 to 30: Critical
-HP from 31 to 70: Wounded
-HP greater than 70: Healthy

Print the corresponding status.
```
### ex4_02
```text 
Skill Requirement

Declare:
-let hp: i32 = 100;
-let mana: i32 = 25;
-let required_mana: i32 = 30;
-let is_stunned: bool = false;

The character can only use the skill when:
-HP is greater than 0.
-Mana meets the requirement.
-The character is not stunned.

Create a Boolean variable can_use_skill and print the result.

Hint: Use && and !.
```
### ex4_03
```text
Player State Machine

Declare:
-let player_state: i32 = 2;

Use match to handle the states:
Value-State
0-Idle
1-Running
2-Attacking
3-Jumping
4-Dead
Other,Unknown State

Requirement: Print the exact corresponding state.
```
### ex5_01
```test
Countdown Timer

Requirements:
-Initialize countdown = 10.
-Use while.
-Print the numbers from 10 down to 1.

When finished, print Start Game!.
```
### ex5_02
```test
Monster Scanner

Declare:
let monsters = [
    "Goblin",
    "Orc",
    "Dead",
    "Dragon",
    "Dead",
    "Slime"
];

Requirements:
-Use for to iterate through the list.
-If monster is "Dead", use continue to skip it.
-Print the names of living monsters.

When encountering "Dragon", also print Boss detected!.
```
### ex5_03
```test
Combat Simulator

Declare:
-let mut player_hp: i32 = 100;
-let monster_damage: i32 = 30;
-let mut turn: i32 = 1;

Requirements:
-Use loop.
-Each turn, the monster deals 30 damage.
-Print HP after each turn.
-If HP is less than or equal to 0, print Player defeated! and stop the loop using break.
-Increment turn after each turn.
-Do not let HP drop below 0.
```
### ex6_01
```text 
Damage Calculator

Create function:
fn calculate_damage(attack: i32, defense: i32) -> i32

Requirements:
- Get Attack and Defense.
- Calculate Damage = Attack - Defense.
- If Damage smaller 0, return 0.
- Call function in main() and print result.
```
### ex6_02
```text 
Healing System

Create function:
fn heal_player(current_hp: i32, heal_amount: i32) -> i32

Requirements:
- Get HP current and healing amount
- Healing amount added to HP.
- Maximum HP is 100.
- If HP surpasses 100, returns only 100.
Example: HP = 80, Heal = 30 → result must be 100.
```
### ex6_03
```text 
Player Status

Create function:
fn is_alive(hp: i32) -> bool

Requirements:
- If HP larger 0, return true.
- If HP equal to or less than 0, return false.
- In main(), use result to print state Player.
```
### ex7_01
```text
Ownership & Move

Create a String:
let player1 = String::from("Knight");

Requirements:
-Transfer ownership from player1 to player2.
-Print player2.
-Try printing player1, but leave that line commented out.
-Explain why player1 can no longer be used.
```
### ex7_02
```text
Borrowing

Create a function:
fn show_player(name: &String)

Requirements:
-Create player_name with the value "Dragon Knight".
-Call the function using &player_name.
-After calling the function, continue printing player_name.
-Explain why the variable can still be used.
```
### ex7_03
```text
Mutable Borrowing

Create a function:
fn take_damage(hp: &mut i32, damage: i32)

Requirements:
-The player has 100 HP.
-Call the function to take 30 damage.
-Take 50 more damage.
-If HP is less than 0, set HP to 0.
-Print HP after taking damage each time.
```
### ex7_04
```text
Mini Challenge: Player Combat v3

Requiremetns:
-Create function:
-fn take_damage(hp: &mut i32, damage: i32)
```
And do:

|Turn	|HP before	|Damage	 |HP after |
|:-----:|:---------:|:------:|:-------:|
|1	    |100		|30	     |70	   |	
|2	    |70			|50	     |20       |
|3	    |20			|50	     |0        |
```text
-Then create more function:
fn show_hp(hp: &i32)
-This Function is onliy read HP and print to screen.

Goal: A function borrow data to change (&mut), a function borrow data to đọc (&).
```
### ex8_01
```text
Player Name

Create function:
fn show_name(name: &str)

Requirement:
1. Create a variable String name player_name, value "Dragon Knight".
2. Create a string literal name boss_name, value "Fire Dragon".
3. Call show_name() with both variable.
4. After call function, continue in player_name and boss_name.
Goal: Understand &str  can taking data from String and string literal.
```
### ex8_02
```text
Monster List

Create function:
fn show_monsters(monsters: &[&str])

Requirement:
1. Create Array include: "Goblin", "Orc", "Dragon", "Slime".
2. Call function to show all Monster.
3. Call function one more to  only show tow Monster first by Slice.
Goal: Understand &[T] and syntax Range.
```
### ex8_03
```text
08.03 – First Word

Create function:
fn first_word(text: &str) -> &str

Requirement:
1. Receive an input string.
2. Return first word before space.
3. If havenot space, return all string.
4. Print result in main().

Suggest: You can use find(' ') to find position space and get String Slice.

Goal: Combine &str, String Slice and Return Value.
```
### ex9_01
```text
Create Player

Create struct Player :
- name: String
- hp: i32
- mana: i32
- damage: i32
Create a character has name "Knight" with HP 100, Mana 50, Damage 20. Print all info.
```
### ex9_02
```text
Player Methods

Write impl Player with three methods:
- take_damage(&mut self, damage: i32): subtraction HP, Do not let HP fall below 0.
- heal(&mut self, amount: i32): heal HP, maximum 100.
- show_status(&self): show character's info.
In main(), try to accept 40 damage, then heal 20 HP.
```
### ex9_03
```text
Constructor

Write associated function:
fn new(name: String) -> Player

This function automatically creates a character with:
- HP = 100
- Mana = 50
- Damage = 20
Then use Player::new() to create character "Dragon Knight".
```