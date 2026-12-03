use core::panic;

enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Waypoint {
    const fn underlying_t(&self) -> i32 {
        match *self {
            Waypoint::Red => 0,
            Waypoint::Orange => 1,
            Waypoint::Yellow => 2,
            Waypoint::Green => 3,
            Waypoint::Blue => 4,
            Waypoint::Violet => 5,
        }
    }

    fn dist(&self, next: &Waypoint) -> u32 {
        let v = if next.underlying_t() > self.underlying_t() {
            next.underlying_t() - self.underlying_t()
        } else {
            6 - (self.underlying_t() - next.underlying_t())
        };
        v.try_into().unwrap()
    }

    fn parse(c: char) -> Waypoint {
        match c {
            'r' => Waypoint::Red,
            'o' => Waypoint::Orange,
            'y' => Waypoint::Yellow,
            'g' => Waypoint::Green,
            'b' => Waypoint::Blue,
            'v' => Waypoint::Violet,
            _ => panic!("Unsupported waypoint type \"{}\"", c),
        }
    }
}

struct StateMachine {
    state: Waypoint,
}

impl StateMachine {
    fn next(&mut self, waypoint: Waypoint) -> u32 {
        let delta = self.state.dist(&waypoint);
        self.state = waypoint;
        delta
    }
}

pub fn solve(input: &str) -> u32 {
    let mut state = StateMachine {
        state: Waypoint::Red,
    };
    let mut dist = 0 as u32;
    for c in input.chars() {
        dist += state.next(Waypoint::parse(c));
    }

    return dist;
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn case1() {
        let program = "roygbv";
        assert_eq!(solve(&program), 11);
    }

    #[test]
    fn case2() {
        let program = "vbgyor";
        assert_eq!(solve(&program), 30);
    }

    #[test]
    fn case3() {
        let program = "vvvvvv";
        assert_eq!(solve(&program), 35);
    }
}
