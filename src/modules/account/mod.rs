//! Proceso «cuenta del usuario autenticado»: coordina `users` y `products` a través de sus
//! interfaces públicas. No tiene tablas, repositorio ni adaptadores (ver «Entre módulos» en
//! AGENTS.md).

pub mod application;
pub mod domain;
pub mod features;
pub mod router;
