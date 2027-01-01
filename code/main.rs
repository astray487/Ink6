use macroquad::prelude::*;
use uilib::{Button,Widget,ButtonStyle};
mod drag_box;
use drag_box::{DragBox, handle_drag_click, draw_blocks, DragClickState};

#[macroquad::main("Ink6-Super")]
async fn main() {
    //main–––––––
    
    let mut user = "no";
    let logo: Texture2D = load_texture("logo.png").await.unwrap();
    let scene_choose = ["main","user/login","python"];
    let mut now_scene = scene_choose[0];
    
   
    let mut but = Button::new("Login",vec2(205.0,700.0))
    .hover(ButtonStyle::new().color(GREEN).size(vec2(300.0,135.0)).font_size(90))
    .normal(ButtonStyle::new().color(GRAY).size(vec2(200.0,90.0)).font_size(60))
    .pressed(ButtonStyle::new().color(PURPLE).size(vec2(400.0,180.0)));
  
  
    let mut python_b = Button::new("PythonC",vec2(205.0,1000.0))
    .hover(ButtonStyle::new().color(GREEN).size(vec2(300.0,135.0)).font_size(90))
    .normal(ButtonStyle::new().color(BLUE).size(vec2(200.0,90.0)).font_size(60))
    .pressed(ButtonStyle::new().color(PURPLE).size(vec2(400.0,180.0)));
    
    //﹉﹉﹉﹉﹉﹉﹉﹉﹉﹉﹉﹉﹉﹉====
    
    //=========user===========
    let mut Q_U_B = Button::new("Retrun",vec2(400.0,800.0));
    
    
    //user––––––––––––––––––
    
    
    
    //========python=========
    let mut python_blocks: Vec<DragBox> = vec![
        DragBox::new(vec2(100.0,100.0), vec2(200.0,90.0), "print"),
        DragBox::new(vec2(100.0,300.0), vec2(200.0,90.0), "main"),
    ];
    python_blocks[0].font_size = 60.0;
    python_blocks[1].font_size = 60.0;
    let mut drag_state = DragClickState::new();
    //==================
    
    
    
    macroquad::file::set_pc_assets_folder("assets");
    
    
    loop{
        
        match now_scene{
            "main" => {
                clear_background(WHITE);
                draw_texture_ex(&logo, 450.0, 40.0, WHITE, DrawTextureParams {
                    dest_size: Some(vec2(180.0, 180.0)), ..Default::default()});
                but.update();
                if but.clicked(){
                    now_scene = scene_choose[1]
                }
                but.draw();
                python_b.update();
                if python_b.clicked(){
                    now_scene = scene_choose[2];
                }
                python_b.draw();
                
                draw_text("Maker: VeInk",450.0,300.0,80.0,BLACK);
                draw_text("Use: Rust",450.0,350.0,80.0,BLACK);
                draw_text("Publisher:VeInk",450.0,400.0,80.0,BLACK);
                draw_text("friend-----",450.0,450.0,80.0,BLACK);
                draw_text("No peoples",450.0,500.0,80.0,BLACK);
            }
            
            "user/login" =>{
                clear_background(WHITE);
                draw_text("Login Or No",200.0,200.0,150.0,BLUE);
                draw_text("Now Don't Have!",200.0,500.0,80.0,RED);
                Q_U_B.update();
                if Q_U_B.clicked(){
                    now_scene = scene_choose[0]
                }
                Q_U_B.draw();
            }
            
            "python" =>{
                clear_background(WHITE);
                handle_drag_click(&mut python_blocks, &mut drag_state);
                draw_blocks(&python_blocks);

                // 高亮选中的块（黄色粗边框）
                if let Some(id) = drag_state.selected {
                    let b = &python_blocks[id];
                    draw_rectangle_lines(
                        b.pos.x - 4.0, b.pos.y - 4.0,
                        b.size.x + 8.0, b.size.y + 8.0,
                        4.0, YELLOW,
                    );
                }
            }
            
            _ => {}
        }
     
        next_frame().await;
    }
}
