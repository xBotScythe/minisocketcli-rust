use crate::user::User;

pub struct Command<'a> {
    pub user: &'a User,
    pub action: String,
    pub run_elevated: bool,
}

pub fn help() {
    println!("Available commands:");
    println!("help - Shows this message!");
    println!("quit - Quits client");
    println!("usercreate <username> <password> - Create a new user. Requires sudo or elevated privileges.");
    println!("userdelete <username> - Deletes a user. Requires sudo or elevated privileges.");
    println!("sudo <command> - Execute a command with elevated privileges");
}
// <'a> ties Command to the lifetime of the User reference it holds
impl<'a> Command<'a> {
    // turns one raw line of input into a command, passing sudo if needed
    // client and server call this on same raw text, neither trust pre-parsed results
    pub fn parse(raw: &str, user: &'a User) -> Command<'a> {
        let trimmed = raw.trim();
        match trimmed.strip_prefix("sudo ") { // cuts out sudo
            Some(rest) => Command {
                user,
                action: rest.to_string(),
                run_elevated: true,
            },
            None => Command {
                user,
                action: trimmed.to_string(),
                run_elevated: false,
            },    
        }
    }

    // checks whether self.user is allowed to run this command
    pub fn validate(&self) -> bool {
        if self.run_elevated && !self.user.can("sudo") {
            eprintln!("Error: Insufficient permissions to run command with sudo.");
            return false;
        }
        return true;
    }
}