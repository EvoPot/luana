use include_dir::Dir;

#[inline(always)]
pub fn exec(src: &'static Dir, assets: &'static Dir) {
    let mut ctx = luana_driver::Context::new(src, assets);
    ctx.run().unwrap();
}
