#![allow(clippy::arc_with_non_send_sync)]
use std::sync::Arc;
use std::{collections::HashMap, sync::Mutex};

use include_dir::{Dir, File, include_dir};
use luana_renderer::Renderer;
use luana_tree::Tree;
use mlua::prelude::*;

static LUANA_DIR: Dir<'static> = include_dir!("luana");

pub struct Context {
    modules: Arc<HashMap<String, &'static File<'static>>>,
    renderer: Arc<Mutex<Renderer>>,
    tree: Arc<Mutex<Tree>>,
    lua: Lua,
}

impl Context {
    pub fn new(src: &'static Dir<'static>, assets: &'static Dir<'static>) -> Self {
        let mut modules = HashMap::new();
        Self::load_modules(src, &mut modules);
        Self::load_luana_modules(&LUANA_DIR, &mut modules);
        println!("{:#?}", &modules);
        let modules = Arc::new(modules);
        let renderer = Arc::new(Mutex::new(Renderer::init()));
        let tree = Arc::new(Mutex::new(Tree::default()));
        let lua = Lua::new();
        Self {
            modules,
            renderer,
            lua,
            tree,
        }
    }

    pub fn run(&mut self) -> LuaResult<()> {
        self.init()?;
        Ok(())
    }

    pub(crate) fn init(&mut self) -> LuaResult<()> {
        self.init_module_load_fn()?;
        self.init_luana_table()?;
        self.eval_tree()?;
        self.lua
            .globals()
            .get::<LuaTable>("luana")?
            .get::<LuaFunction>("rebuild")?
            .call::<()>(())?;
        Ok(())
    }

    pub(crate) fn eval_tree(&mut self) -> LuaResult<()> {
        let tree = self.tree.clone();
        tree.lock()
            .unwrap()
            .initstate(self.lua.load(r#"require("main")"#).eval()?)?;
        self.renderer.lock().unwrap().flush();
        println!("{:#?}", self.tree.clone());
        Ok(())
    }

    pub(crate) fn init_luana_table(&mut self) -> LuaResult<()> {
        let globals = self.lua.globals();
        let luana = self.lua.create_table()?;
        luana.set("rect", self.init_rect_fn()?)?;
        luana.set("rebuild", self.init_rebuild_fn()?)?;
        globals.set("luana", luana)?;
        Ok(())
    }

    pub(crate) fn init_rebuild_fn(&mut self) -> LuaResult<LuaFunction> {
        let tree = self.tree.clone();
        let renderer = self.renderer.clone();
        self.lua.create_function(move |lua, _: ()| {
            let tree = tree.lock().unwrap();
            for child in tree.children.iter() {
                let layout = &child.layout.into_table(lua)?;
                let buildfn = &child.buildfn;
                let state = &child.state;
                buildfn.call::<()>((layout, state))?;
            }
            renderer.lock().unwrap().flush();
            Ok(())
        })
    }

    pub(crate) fn init_rect_fn(&mut self) -> LuaResult<LuaFunction> {
        let renderer = self.renderer.clone();
        self.lua.create_function(
            move |_, (x, y, w, h, r, g, b): (f32, f32, f32, f32, f32, f32, f32)| {
                let mut renderer = renderer.lock().unwrap();
                renderer.draw.push_rgb_vertex([x, y], [r, g, b]);
                renderer.draw.push_rgb_vertex([x + w, y], [r, g, b]);
                renderer.draw.push_rgb_vertex([x, y + h], [r, g, b]);
                renderer.draw.push_rgb_vertex([x + w, y], [r, g, b]);
                renderer.draw.push_rgb_vertex([x + w, y + h], [r, g, b]);
                renderer.draw.push_rgb_vertex([x, y + h], [r, g, b]);
                Ok(())
            },
        )
    }

    pub(crate) fn init_module_load_fn(&mut self) -> LuaResult<()> {
        let globals = self.lua.globals();
        let package: LuaTable = globals.get("package")?;
        let searchers: LuaTable = package.get("searchers")?;
        let modules = self.modules.clone();
        let loadfn = self.lua.create_function(move |lua, module_name: String| {
            let file = modules.get(&module_name).expect("no module with such name");
            let src = file.contents_utf8().expect("file contents not valid utf8");
            let chunk = lua.load(src).set_name(&module_name);
            chunk.into_function()
        })?;
        searchers.set(1, loadfn)?;
        Ok(())
    }

    pub(crate) fn load_modules(
        dir: &'static Dir,
        loader: &mut HashMap<String, &'static File<'static>>,
    ) {
        for file in dir.files() {
            let path = file.path();
            if path.extension().unwrap().to_str() == Some("lua") {
                let mut module = path.with_extension("").to_string_lossy().to_string();
                module = module.replace("/", ".");
                loader.insert(module, file);
            }
            for dir in dir.dirs() {
                Self::load_modules(dir, loader);
            }
        }
    }

    pub(crate) fn load_luana_modules(
        dir: &'static Dir,
        loader: &mut HashMap<String, &'static File<'static>>,
    ) {
        for file in dir.files() {
            let path = file.path();
            if path.extension().unwrap().to_str() == Some("lua") {
                let mut module = path.with_extension("").to_string_lossy().to_string();
                module = format!("luana.{}", module.replace("/", "."));
                loader.insert(module, file);
            }
            for dir in dir.dirs() {
                Self::load_luana_modules(dir, loader);
            }
        }
    }
}
