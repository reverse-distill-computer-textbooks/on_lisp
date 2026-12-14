//! Once-only expansion over a closed AST. Generated IDs have a separate namespace.
use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Key { User(&'static str), Generated(u64) }

#[derive(Clone)]
enum Ast {
    Var(Key), Read(&'static str), Add(Box<Ast>, Box<Ast>), Let(Key, Box<Ast>, Box<Ast>),
}
fn run(ast: &Ast, env: &HashMap<Key, i64>, trace: &mut Vec<&'static str>) -> i64 {
    match ast {
        Ast::Var(key) => env[key],
        Ast::Read(name) => { trace.push(name); env[&Key::User(name)] }
        Ast::Add(left, right) => run(left, env, trace) + run(right, env, trace),
        Ast::Let(key, value, body) => {
            let value = run(value, env, trace);
            let mut local = env.clone();
            local.insert(*key, value);
            run(body, &local, trace)
        }
    }
}

#[derive(Default)]
struct Expander(u64);
impl Expander {
    fn twice(&mut self, expr: Ast) -> Ast {
        let key = Key::Generated(self.0);
        self.0 = self.0.checked_add(1).expect("generated ID space exhausted");
        let r = Ast::Var(key);
        Ast::Let(key, Box::new(expr), Box::new(Ast::Add(Box::new(r.clone()), Box::new(r))))
    }
}

fn main() {
    let mut trace = Vec::new();
    let ast = Expander::default().twice(Ast::Read("temp"));
    let value = run(&ast, &HashMap::from([(Key::User("temp"), 7)]), &mut trace);
    println!("value={value} reads={}", trace.len());
}

#[test]
fn nested_expansions() {
    for n in -32..=32 {
        for name in ["temp", "0", "1", "x"] {
            let mut e = Expander::default();
            let input = Ast::Read(name);
            let inner = e.twice(input.clone());
            let ast = e.twice(inner);
            let mut trace = Vec::new();
            let env = HashMap::from([(Key::User(name), n)]);
            assert_eq!(run(&ast, &env, &mut trace), 4*n);
            assert_eq!(trace, [name]);
            trace.clear();
            let naive = Ast::Add(Box::new(input.clone()), Box::new(input));
            assert_eq!(run(&naive, &env, &mut trace), 2*n);
            assert_eq!(trace, [name, name]);
        }
    }
}
