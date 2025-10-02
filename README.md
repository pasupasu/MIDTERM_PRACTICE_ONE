# Comprehension Questions

## Lecture 1: Basic zsh/bash commands

- How do you see your working directory?
- How do you see the contents of a directory?
- What options can you attach to the previous command to see both additional file information and hidden files?
- How do you make a folder?
- How do you move into a folder?
- How do you move into the parent folder if you don't know your current path?
- How do you move into your home directory if you don't know your current path?
- How do you delete a directory?
- How do you delete a directory and all of its contents, overriding any issues?

## Lecture 2: Basic git commands

 - How do you clone a GitHub repo into your local machine?
 - How do you see what changes you've made since your last commit and which stages are staged for commit?
 - How do you switch to a different branch?
 - How do you make a new git branch and switch to it?
 - How do you stage all recent changes to be added to your next commit?
 - How do you create a new commit with staged changes?
 - How do you send what's on your local machine to GitHub?
 - How do you get changes from GitHub to your machine?

## Lecture 3: Cargo commands

- How do you create/initialize a new cargo project?
- How do you compile and run a cargo project?
- What does it mean to run a cargo project in release state?
- How to compile a cargo project without running?
- How do you check for errors without compiling a project?
- How do you run tests on a project?

## Lecture 4: Compilers vs Interpreters

- What's the difference between a compiled and interpreted lagnauge?
- What's the difference between a runtime and compile error?

## Comprehension Rust Questions

- What is the difference between a statement and an expression?
- What does Rust automatically expect you to return when you don't specify?
- What do the following traits do: PartialEq, Debug?

## Applied Rust Questions

### Debugging

What must be added to this function for it to work?
```rust
// doubles the value of x and returns it
fn double(x) {
    2 * x
}
```

Find at least three errors in the following code:
```rust
//Outlines possible factor-states for a number
enum NumberStatus {
    Factor,
    NotFactor,
    PrimeFactor
}

// Checks whether y is a factor of x
fn compare_numbers(x: i32, y: i32) -> Option<NumberStatus> {
    if y = 0 {
        None
    }

    match x {
        x if x % y == 0 => Ok(NumberStatus::Factor)
        x if x % y == 0 and check_prime(x: i32) => Ok(NumberStatus::PrimeFactor)
        x if x % y != 0 => Ok(NumberStatus::NotFactor)
    }

}

// Checks whether a number is prime (don't worry about the math behind this lol its right trust)
fn check_prime(x: i32) -> bool {

    let y = match x {
        a if a < 2 => false,
        a if [2, 3].contains(&a) => false,
        a if a % 2 == 0 => false,
        _ => true
    }

    let i = 3;
    while i * i <= x {
        if x % i == 0 { false; }
        i += 2;
    }
    
    y
}

```