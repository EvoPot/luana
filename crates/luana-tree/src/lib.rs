use std::collections::HashSet;

use mlua::prelude::*;

#[derive(Default, Clone, Debug)]
pub struct Tree {
    pub children: Vec<Child>,
}

impl Tree {
    pub fn initstate(&mut self, tree: LuaTable) -> LuaResult<()> {
        self.children.clear();
        let layout = Layout::default();
        let buildfn = tree.get("build")?;
        let props = Prop::from_strings(tree.get("props")?)?;
        let onclick = tree.get("onclick")?;
        let onscroll = tree.get("onscroll")?;
        let state = tree.get("initstate")?;
        self.build_children_initstate(tree.get("children")?, props.clone(), layout)?;
        self.children.push(Child {
            layout,
            props,
            buildfn,
            onclick,
            onscroll,
            state,
        });
        Ok(())
    }

    fn build_children_initstate(
        &mut self,
        input: Vec<LuaTable>,
        props: HashSet<Prop>,
        layout: Layout,
    ) -> LuaResult<()> {
        let len = input.len() as f32;
        let mut x = layout.x;
        let mut y = layout.y;
        let (w, mut addx) = if props.contains(&Prop::Row) {
            (layout.w / len, layout.w / len)
        } else {
            (layout.w, 0.)
        };
        let (h, mut addy) = if props.contains(&Prop::Column) {
            (layout.h / len, layout.h / len)
        } else {
            (layout.h, 0.)
        };
        if props.contains(&Prop::Stack) {
            addx = 0.;
            addy = 0.;
        }

        for table in input {
            let children = table.get("children")?;
            let props = Prop::from_strings(table.get("props")?)?;
            let layout = Layout { x, y, w, h };
            let buildfn = table.get("build")?;
            let onclick = table.get("onclick")?;
            let onscroll = table.get("onscroll")?;
            let state = table.get("initstate")?;
            self.children.push(Child {
                layout,
                props: props.clone(),
                buildfn,
                onclick,
                onscroll,
                state,
            });
            self.build_children_initstate(children, props, layout)?;
            x += addx;
            y += addy;
        }
        Ok(())
    }
}

#[derive(Clone, Debug)]
pub struct Child {
    pub layout: Layout,
    pub props: HashSet<Prop>,
    pub buildfn: LuaFunction,
    pub onclick: Option<LuaFunction>,
    pub onscroll: Option<LuaFunction>,
    pub state: LuaValue,
}

#[derive(Debug, Clone, Copy)]
pub struct Layout {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Layout {
    pub fn into_table(&self, lua: &Lua) -> LuaResult<LuaTable> {
        let table = lua.create_table()?;
        table.set("x", self.x)?;
        table.set("y", self.y)?;
        table.set("w", self.w)?;
        table.set("h", self.h)?;
        Ok(table)
    }
}

impl Default for Layout {
    fn default() -> Self {
        Self {
            w: 2.,
            h: 2.,
            x: -1.,
            y: -1.,
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Prop {
    Row,
    Column,
    Stack,
}

impl Prop {
    pub(crate) fn from_strings(input: Vec<String>) -> LuaResult<HashSet<Self>> {
        let err1 = LuaResult::Err(LuaError::SyntaxError {
            message: "prop already exists".into(),
            incomplete_input: true,
        });
        let err2 = LuaResult::Err(LuaError::SyntaxError {
            message: "unrecognized prop".into(),
            incomplete_input: true,
        });
        let mut out = HashSet::new();
        for str in input {
            match str.as_str() {
                "row" => {
                    if !out.insert(Prop::Row) {
                        return err1;
                    }
                }
                "column" => {
                    if !out.insert(Prop::Column) {
                        return err1;
                    }
                }
                "stack" => {
                    if !out.insert(Prop::Stack) {
                        return err1;
                    }
                }
                _ => return err2,
            }
        }
        Ok(out)
    }
}
