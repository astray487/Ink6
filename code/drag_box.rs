use macroquad::prelude::*;

pub type BlockId = usize;

const SNAP_DIST: f32 = 60.0;
const PREVIEW_DIST: f32 = 120.0;

pub struct DragBox {
    pub pos: Vec2,
    pub size: Vec2,
    pub label: String,
    pub font_size: f32,
    pub down: Option<BlockId>,
    pub up: Option<BlockId>,
    pub dragging: bool,
    pub offset: Vec2,
}

impl DragBox {
    pub fn new(pos: Vec2, size: Vec2, label: &str) -> Self {
        Self {
            pos,
            size,
            label: label.to_string(),
            font_size: 24.0,
            down: None,
            up: None,
            dragging: false,
            offset: vec2(0.0, 0.0),
        }
    }

    pub fn contains(&self, p: Vec2) -> bool {
        p.x >= self.pos.x
            && p.x <= self.pos.x + self.size.x
            && p.y >= self.pos.y
            && p.y <= self.pos.y + self.size.y
    }

    pub fn bottom_anchor(&self) -> Vec2 {
        vec2(self.pos.x + self.size.x / 2.0, self.pos.y + self.size.y)
    }

    pub fn top_anchor(&self) -> Vec2 {
        vec2(self.pos.x + self.size.x / 2.0, self.pos.y)
    }

    pub fn draw(&self) {
        let mpos = vec2(mouse_position().0, mouse_position().1);
        let color = if self.dragging {
            ORANGE
        } else if self.contains(mpos) {
            YELLOW
        } else {
            SKYBLUE
        };

        draw_rectangle(self.pos.x, self.pos.y, self.size.x, self.size.y, color);
        draw_rectangle_lines(self.pos.x, self.pos.y, self.size.x, self.size.y, 2.0, DARKBLUE);

        let dims = measure_text(&self.label, None, self.font_size as u16, 1.0);
        let tx = self.pos.x + (self.size.x - dims.width) / 2.0;
        let ty = self.pos.y + (self.size.y + dims.height) / 2.0;
        draw_text(&self.label, tx, ty, self.font_size, BLACK);
    }
}

fn draw_dashed_line(
    x1: f32, y1: f32, x2: f32, y2: f32,
    color: Color, thickness: f32, dash: f32, gap: f32,
) {
    let from = vec2(x1, y1);
    let to = vec2(x2, y2);
    let delta = to - from;
    let length = delta.length();
    if length < 1.0 {
        return;
    }

    let dir = delta / length;
    let mut cursor = 0.0;
    while cursor < length {
        let s = from + dir * cursor;
        let e = from + dir * (cursor + dash).min(length);
        draw_line(s.x, s.y, e.x, e.y, thickness, color);
        cursor += dash + gap;
    }
}

fn cubic_bezier(p0: Vec2, p1: Vec2, p2: Vec2, p3: Vec2, t: f32) -> Vec2 {
    let u = 1.0 - t;
    let tt = t * t;
    let uu = u * u;
    p0 * (uu * u) + p1 * (3.0 * uu * t) + p2 * (3.0 * u * tt) + p3 * (tt * t)
}

fn draw_bezier(p0: Vec2, p1: Vec2, p2: Vec2, p3: Vec2, thickness: f32, color: Color) {
    let steps = 32;
    let mut prev = p0;
    for i in 1..=steps {
        let t = i as f32 / steps as f32;
        let cur = cubic_bezier(p0, p1, p2, p3, t);
        draw_line(prev.x, prev.y, cur.x, cur.y, thickness, color);
        prev = cur;
    }
}

pub fn draw_connections_curved(blocks: &[DragBox]) {
    for b in blocks {
        if let Some(child_id) = b.down {
            if let Some(child) = blocks.get(child_id) {
                let from = b.bottom_anchor();
                let to = child.top_anchor();
                let ctrl_off = 60.0;
                let p1 = from + vec2(0.0, ctrl_off);
                let p2 = to - vec2(0.0, ctrl_off);
                draw_bezier(from, p1, p2, to, 4.0, DARKBLUE);
            }
        }
    }
}

pub fn draw_anchors(blocks: &[DragBox]) {
    for b in blocks {
        let bottom = b.bottom_anchor();
        if b.down.is_some() {
            draw_circle(bottom.x, bottom.y, 5.0, DARKBLUE);
        } else {
            draw_circle_lines(bottom.x, bottom.y, 6.0, 2.0, GRAY);
        }

        let top = b.top_anchor();
        if b.up.is_some() {
            draw_circle(top.x, top.y, 5.0, DARKBLUE);
        } else {
            draw_circle_lines(top.x, top.y, 6.0, 2.0, GRAY);
        }
    }
}

pub fn draw_snap_preview(blocks: &[DragBox], dragged: BlockId) {
    let from = blocks[dragged].bottom_anchor();

    let mut nearest: Option<(BlockId, f32)> = None;
    for (i, b) in blocks.iter().enumerate() {
        if i == dragged || b.up.is_some() {
            continue;
        }
        if is_in_subtree(blocks, dragged, i) {
            continue;
        }
        let d = from.distance(b.top_anchor());
        if d < PREVIEW_DIST && nearest.map_or(true, |(_, bd)| d < bd) {
            nearest = Some((i, d));
        }
    }

    if let Some((target_id, _)) = nearest {
        let to = blocks[target_id].top_anchor();
        draw_dashed_line(from.x, from.y, to.x, to.y, GREEN, 3.0, 8.0, 6.0);
        draw_circle(to.x, to.y, 8.0, GREEN);
    }
}

pub fn move_subtree(blocks: &mut [DragBox], root: BlockId, delta: Vec2) {
    let mut cur = blocks[root].down;
    while let Some(cid) = cur {
        blocks[cid].pos += delta;
        cur = blocks[cid].down;
    }
}

pub fn is_in_subtree(blocks: &[DragBox], root: BlockId, target: BlockId) -> bool {
    let mut cur = blocks[root].down;
    while let Some(cid) = cur {
        if cid == target {
            return true;
        }
        cur = blocks[cid].down;
    }
    false
}

pub fn try_connect(blocks: &mut [DragBox], dragged: BlockId) {
    let from = blocks[dragged].bottom_anchor();

    let mut best: Option<(BlockId, f32)> = None;
    for (i, b) in blocks.iter().enumerate() {
        if i == dragged || b.up.is_some() {
            continue;
        }
        if is_in_subtree(blocks, dragged, i) {
            continue;
        }
        let d = from.distance(b.top_anchor());
        if d < SNAP_DIST && best.map_or(true, |(_, bd)| d < bd) {
            best = Some((i, d));
        }
    }

    if let Some((target, _)) = best {
        let target_top = blocks[dragged].bottom_anchor();
        let delta = target_top - blocks[target].top_anchor();
        blocks[target].pos += delta;
        move_subtree(blocks, target, delta);

        blocks[dragged].down = Some(target);
        blocks[target].up = Some(dragged);
    }
}

pub struct DragClickState {
    pub selected: Option<BlockId>,
    press_block: Option<BlockId>,
    press_pos: Vec2,
    is_dragging: bool,
}

impl DragClickState {
    pub fn new() -> Self {
        Self {
            selected: None,
            press_block: None,
            press_pos: vec2(0.0, 0.0),
            is_dragging: false,
        }
    }
}

pub fn handle_drag_click(blocks: &mut Vec<DragBox>, state: &mut DragClickState) {
    let mpos = vec2(mouse_position().0, mouse_position().1);
    const DRAG_THRESHOLD: f32 = 8.0;

    if is_mouse_button_pressed(MouseButton::Left) {
        state.press_block = blocks.iter().position(|b| b.contains(mpos));
        state.press_pos = mpos;
        state.is_dragging = false;
    }

    if let Some(id) = state.press_block {
        if !state.is_dragging && mpos.distance(state.press_pos) > DRAG_THRESHOLD {
            state.is_dragging = true;
            if let Some(pid) = blocks[id].up.take() {
                blocks[pid].down = None;
            }
            blocks[id].dragging = true;
            blocks[id].offset = state.press_pos - blocks[id].pos;
        }
        if state.is_dragging {
            let new_pos = mpos - blocks[id].offset;
            let delta = new_pos - blocks[id].pos;
            blocks[id].pos = new_pos;
            move_subtree(blocks, id, delta);
        }
    }

    if is_mouse_button_released(MouseButton::Left) {
        if state.is_dragging {
            if let Some(id) = state.press_block {
                blocks[id].dragging = false;
                try_connect(blocks, id);
            }
        } else {
            click_logic(blocks, &mut state.selected, state.press_block);
        }
        state.press_block = None;
        state.is_dragging = false;
    }
}

fn click_logic(
    blocks: &mut Vec<DragBox>,
    selected: &mut Option<BlockId>,
    clicked: Option<BlockId>,
) {
    if let Some(clicked) = clicked {
        match *selected {
            None => *selected = Some(clicked),
            Some(id) if id == clicked => *selected = None,
            Some(id) => {
                let ok = blocks[clicked].up.is_none()
                    && blocks[id].down.is_none()
                    && !is_in_subtree(blocks, id, clicked);
                if ok {
                    let target_top = blocks[id].bottom_anchor();
                    let delta = target_top - blocks[clicked].top_anchor();
                    blocks[clicked].pos += delta;
                    move_subtree(blocks, clicked, delta);
                    blocks[id].down = Some(clicked);
                    blocks[clicked].up = Some(id);
                    *selected = Some(clicked);
                } else {
                    *selected = None;
                }
            }
        }
    } else {
        if let Some(id) = *selected {
            if let Some(pid) = blocks[id].up.take() {
                blocks[pid].down = None;
            }
        }
        *selected = None;
    }
}

pub fn draw_blocks(blocks: &[DragBox]) {
    draw_connections_curved(blocks);
    if let Some(id) = blocks.iter().position(|b| b.dragging) {
        draw_snap_preview(blocks, id);
    }
    draw_anchors(blocks);
    for b in blocks {
        b.draw();
    }
}
