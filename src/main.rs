struct Member {
    username: String,
    email: String,
    age: u64,
    active: bool,
}

impl Member {
    fn tinh_luong(&self) -> u64 {
        self.age * 1000
    }

    fn is_active(&self) -> bool {
        self.active
    }

    fn so_sanh(&self, member_khac: &Member) -> bool {
        self.age > member_khac.age && self.active == member_khac.active
    }
}

fn main() {
    let member3 = create_new_member(
        String::from("JaneDoe 3"),
        String::from("Thuan3@gmail.com"),
        30,
        true
    );

    print!("{}'s salary is: {}", member3.username, member3.tinh_luong());
    print!("{} is active: {}", member3.username, member3.is_active());
    print!("{} is older and more active than the other member: {}", member3.username, member3.so_sanh(&member3));
}

fn create_new_member(username: String, email: String, age: u64, active: bool) -> Member {
    Member {
        username: username,
        email: email,
        age: age,
        active: active,
    }
}