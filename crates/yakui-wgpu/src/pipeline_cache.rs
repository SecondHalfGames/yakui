use std::collections::HashMap;

type PipelineConstructor = Box<
    dyn Fn(&wgpu::Device, &wgpu::PipelineLayout, wgpu::TextureFormat, u32) -> wgpu::RenderPipeline,
>;

pub struct PipelineCache {
    layout: wgpu::PipelineLayout,
    storage: HashMap<CacheKey, wgpu::RenderPipeline>,
    constructor: PipelineConstructor,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct CacheKey {
    surface_format: wgpu::TextureFormat,
    samples: u32,
}

impl PipelineCache {
    pub fn new(layout: wgpu::PipelineLayout, constructor: PipelineConstructor) -> Self {
        Self {
            layout,
            storage: Default::default(),
            constructor,
        }
    }

    pub fn get(
        &mut self,
        device: &wgpu::Device,
        surface_format: wgpu::TextureFormat,
        samples: u32,
    ) -> wgpu::RenderPipeline {
        let key = CacheKey {
            surface_format,
            samples,
        };

        if let Some(existing) = self.storage.get(&key).cloned() {
            return existing;
        }

        let pipeline = (self.constructor)(device, &self.layout, surface_format, samples);
        self.storage.insert(key, pipeline.clone());

        pipeline
    }
}
