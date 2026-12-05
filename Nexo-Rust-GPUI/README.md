# Nexo Rust + GPUI

Fork independiente del Nexo original. Esta carpeta no reemplaza ni modifica su código.

## Estado

Prototipo funcional inicial. Lee accesos directos `.lnk` de los menús Inicio de usuario y del equipo, filtra nombres con el teclado y abre el acceso elegido al hacer clic o presionar Enter. Muestra hasta doce resultados en una ventana sin barra de título, con un botón propio para cerrar. Todavía no conecta la búsqueda del índice de Windows, los widgets, el atajo global, la persistencia, los iconos reales ni el instalador. No está pensado para reemplazar la versión que usas.

## Tecnología

- Rust 2024.
- GPUI upstream 0.2.2.
- Backend Win32 y DirectWrite integrado en GPUI.

GPUI está en desarrollo activo y aún no alcanza 1.0. Cargo.lock fija las versiones exactas para que las compilaciones sean repetibles.

## Ejecutar

Requiere Rust estable, MSVC y el Windows SDK.

```powershell
cargo run
```

## Siguiente trabajo

1. Revisar la ventana en el equipo y comprobar el primer pintado y el uso de memoria.
2. Portar una búsqueda funcional y carga de aplicaciones en segundo plano.
3. Medir contra Nexo actual con las mismas condiciones antes de atribuir mejoras a Rust/GPUI.
4. Migrar por etapas los hooks de Windows, widgets, configuración, temas, iconos y arrastrar y soltar.
