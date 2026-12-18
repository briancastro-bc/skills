# Skills para desarrolladores y creadores de contenido

Colección de **skills** (habilidades) para agentes de inteligencia artificial como Claude Code, Codex, OpenCode o Cursor. Cada skill le enseña al agente un proceso concreto (modelar un dominio, especificar un proyecto, documentar una decisión de arquitectura o escribir el guion de un video corto) para que lo haga siempre igual, con criterio profesional y sin inventar datos.

## Skills disponibles

| Skill | Para qué sirve | Se activa cuando hablas de… |
| --- | --- | --- |
| [`spec-definition`](skills/spec-definition/SKILL.md) | Convierte una idea en una SPEC legible, la divide en historias de usuario del MVP y propuestas fuera de alcance, y las mantiene coherentes mientras evolucionan. | Un proyecto o funcionalidad nueva, requisitos, SPEC, historias de usuario, alcance del MVP |
| [`ddd-modeling`](skills/ddd-modeling/SKILL.md) | Modela desde el núcleo del dominio (bounded contexts, agregados, value objects, eventos, casos de uso) y vigila que el modelo DDD no se degrade con el tiempo, en cualquier lenguaje. | DDD, dominio, bounded context, agregado, arquitectura hexagonal |
| [`adr-definition`](skills/adr-definition/SKILL.md) | Redacta, revisa, reemplaza e indexa Architecture Decision Records siguiendo el proceso de ADR de AWS, sin inventar justificaciones. | ADR, decisión de arquitectura, trade-offs, registro de decisiones |
| [`content-creator-script-writer`](skills/content-creator-script-writer/SKILL.md) | Escribe guiones por escenas para videos cortos de datos curiosos (Reels, TikTok, Shorts): voz en off, palabras clave marcadas, efectos de sonido, íconos, motion graphics y plan de grabación. Cuando el video está grabado, pasa la edición a `content-creator-video-editor`. | Un reel, TikTok, short, guion, dato curioso, idea de video |
| [`content-creator-video-editor`](skills/content-creator-video-editor/SKILL.md) | Edita videos cortos con acabado profesional para cualquier nicho (general, educativo/tech, storytelling/vlog, producto/UGC, entretenimiento/podcast, datos curiosos) con las referencias de tu proyecto (fuentes, colores, SFX, música, referencias visuales): jump cuts, zooms con intención, transiciones, efectos, corrección de color e iluminación, subtítulos palabra a palabra con palabras clave resaltadas, íconos, música y SFX. No trae fuentes ni estilos propios: los toma de tu flujo de trabajo. Renderiza tu metraje automáticamente con ffmpeg, crea motion graphics con Remotion y da recetas paso a paso para CapCut y DaVinci Resolve. | Editar un video, subtítulos, zooms, transiciones, efectos visuales, color, iluminación, efectos de sonido, "usa estas referencias", "que quede profesional", CapCut, DaVinci, Remotion |
| [`content-creator-video-viewer`](skills/content-creator-video-viewer/SKILL.md) | Hace ingeniería inversa de videos cortos (desde un enlace o archivo): gancho, estructura, ritmo de cortes, efectos, texto en pantalla y diseño de sonido, con evidencia por timestamp. Luego crea conceptos y guiones nuevos y originales con potencial viral. Incluye scripts (ffmpeg, Whisper, librosa) para que cualquier agente pueda "ver" el video. | Un video de referencia, un enlace de TikTok/Reels/Shorts, por qué se hizo viral, cómo replicar un efecto o una transición, ideas "como este video" |

### Flujo sugerido para proyectos de software

Las skills de desarrollo se complementan:

1. **`spec-definition`**: qué se va a construir y qué queda fuera.
2. **`ddd-modeling`**: cómo se modela el dominio que describe la SPEC.
3. **`adr-definition`**: por qué se tomó cada decisión de arquitectura importante.

## Instalación

Usa el instalador [`skills`](https://www.npmjs.com/package/skills), que detecta tu agente y copia las skills en su carpeta:

```bash
# Todas las skills
npx skills@latest add briancastro-bc/skills

# Una skill específica
npx skills@latest add briancastro-bc/skills --skill <nombre>
npx skills@latest add briancastro-bc/skills --skill ddd-modeling

# Con pnpm
pnpm dlx skills add briancastro-bc/skills
pnpm dlx skills add briancastro-bc/skills --skill <nombre>
```

También puedes instalarlas a mano: copia la carpeta de la skill (por ejemplo `skills/spec-definition/`) en la carpeta de skills de tu agente, como `~/.claude/skills/` para Claude Code o `.claude/skills/` dentro de tu proyecto.

## Cómo se usan

No hace falta invocarlas: el agente lee la descripción de cada skill y la carga sola cuando tu pedido coincide con sus disparadores. Por ejemplo:

- *"Quiero armar una app para reservar canchas de fútbol, ayúdame a definirla"* → `spec-definition`
- *"Modela el contexto de pagos con DDD en TypeScript"* → `ddd-modeling`
- *"Documenta por qué elegimos PostgreSQL en lugar de MongoDB"* → `adr-definition`
- *"Hagamos un reel sobre por qué los flamencos son rosados"* → `content-creator-script-writer`
- *"Ya grabé el video del dato de los flamencos (está en raw/toma1.mp4) y las fuentes y referencias están en refs/, edítalo con subtítulos y zooms"* → `content-creator-video-editor`
- *"Mira este TikTok y dime por qué se hizo viral; quiero hacer algo parecido para mi canal de cocina"* → `content-creator-video-viewer`

Si tu agente lo permite, también puedes pedirla por su nombre (en Claude Code, `/nombre-de-la-skill`).

**Idioma**: las skills están escritas en inglés para que cualquier agente las interprete igual, pero responden y generan sus documentos en el idioma en que les hables.

## ¿Por qué usarlas?

- **Resultados consistentes**: el agente sigue el mismo proceso cada vez, en lugar de improvisar una estructura distinta en cada conversación.
- **Sin datos inventados**: todas tienen reglas explícitas para preguntar cuando falta información (contexto de una decisión, requisitos, recursos de un video) y para verificar los datos antes de usarlos.
- **Criterio profesional incluido**: recogen prácticas de referencia (DDD, el proceso de ADR de AWS, especificación por historias de usuario, edición de video de formato corto) para que no tengas que explicárselas al agente.
- **Contexto liviano**: cada skill carga un `SKILL.md` corto y solo lee sus referencias detalladas cuando las necesita, así no llena la ventana de contexto del agente.
- **Editables**: son archivos Markdown. Puedes ajustar las reglas, plantillas o el estilo visual a tu forma de trabajar.

## Estructura del repositorio

```text
skills/
└── <nombre-de-la-skill>/
    ├── SKILL.md       # Instrucciones principales, disparadores y reglas
    ├── references/    # Guías detalladas que el agente lee cuando las necesita
    └── assets/        # Plantillas y ejemplos (opcional)
```

Cada `SKILL.md` empieza con un encabezado YAML (`name`, `description` con los disparadores, `license` y `metadata` con autor y versión).

## Contribuir

Las sugerencias y correcciones son bienvenidas mediante *issues* o *pull requests*. Si propones una skill nueva:

- Sigue la estructura de carpetas de arriba y el formato del encabezado de `SKILL.md`.
- Escribe la skill en inglés y deja que el idioma de salida dependa del usuario.
- Mantén el `SKILL.md` breve y lleva los detalles a `references/`.
- Los commits los revisa y aprueba una persona antes de integrarse.

## Licencia

[MIT](LICENSE).
