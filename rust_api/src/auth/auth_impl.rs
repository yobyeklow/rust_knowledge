use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};

pub fn hash_password(password:&str)->Result<String,argon2::password_hash::Error>{
    let salt = SaltString::generate(&mut OsRng);
    Ok(Argon2::default()
        .hash_password(password.as_bytes(),&salt)?
        .to_string()
    )
}
pub fn verify_password(password:&str,hash:&str)->bool{
    let parsed = match PasswordHash::new(hash){
        Ok(p) => p,
        Err(_) => return false,
    };
    Argon2::default()
        .verify_password(password.as_bytes(),&parsed)
        .is_ok()
}
