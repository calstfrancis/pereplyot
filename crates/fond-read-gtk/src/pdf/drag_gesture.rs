use super::*;

pub(super) fn install_drag_gesture(ui: &PdfUi) {
    install_page_drag(ui, &ui.picture, &ui.drag_preview, &ui.drag_live_rect, 0);
    install_page_drag(
        ui,
        &ui.right_picture,
        &ui.right_drag_preview,
        &ui.right_drag_live_rect,
        1,
    );
}

/// `page_offset` is 0 for the page the reader is on and 1 for the facing page of a spread.
fn install_page_drag(
    ui: &PdfUi,
    picture: &gtk4::Picture,
    drag_preview: &gtk4::DrawingArea,
    drag_live_rect: &DragRectCell,
    page_offset: u16,
) {
    let PdfUi {
        host,
        reader,
        reader_window,
        render,
        ..
    } = ui.clone();
    let (picture, drag_preview, drag_live_rect) = (
        picture.clone(),
        drag_preview.clone(),
        drag_live_rect.clone(),
    );
    // Click-drag on the page creates a highlight: the dragged rectangle (in the render's own
    // pixel grid — the Picture is size-requested to exactly that, so widget-local coordinates
    // from the gesture already are that grid) converts to PDF-space quadpoints via the current
    // page's point size, and is appended to the sidecar and written straight to disk.
    {
        let drag = gtk4::GestureDrag::new();
        let reader = reader.clone();
        let render = render.clone();
        let reader_window_for_drag = reader_window.clone();
        let picture_for_popover = picture.clone();
        let picture_for_size = picture.clone();
        let host = host.clone();
        {
            let live_rect = drag_live_rect.clone();
            let drag_preview = drag_preview.clone();
            drag.connect_drag_begin(move |_gesture, start_x, start_y| {
                live_rect.set(Some((start_x, start_y, start_x, start_y)));
                drag_preview.queue_draw();
            });
        }
        {
            let live_rect = drag_live_rect.clone();
            let drag_preview = drag_preview.clone();
            drag.connect_drag_update(move |gesture, offset_x, offset_y| {
                let Some((start_x, start_y)) = gesture.start_point() else {
                    return;
                };
                live_rect.set(Some((
                    start_x,
                    start_y,
                    start_x + offset_x,
                    start_y + offset_y,
                )));
                drag_preview.queue_draw();
            });
        }
        {
            let live_rect = drag_live_rect.clone();
            let drag_preview = drag_preview.clone();
            drag.connect_drag_end(move |gesture, offset_x, offset_y| {
                live_rect.set(None);
                drag_preview.queue_draw();
                if offset_x.abs() < MIN_DRAG_PX && offset_y.abs() < MIN_DRAG_PX {
                    return;
                }
                if pin::is_active(&reader) {
                    if let Some((sx, sy)) = gesture.start_point() {
                        let (page, w, h) = {
                            let r = reader.borrow();
                            let (w, h) = picture_for_size.size_request();
                            (r.page + page_offset, w as f64, h as f64)
                        };
                        pin::finish(&reader, page, (sx, sy, sx + offset_x, sy + offset_y), w, h);
                    }
                    return;
                }
                if reader.borrow().rotation != 0 {
                    // See `ReaderState::rotation`'s doc comment — the coordinate math below
                    // assumes an unrotated page, and the rotate control is meant to be
                    // disabled outside single-page mode anyway, so this should be
                    // unreachable via the UI; guarded regardless since a stray drag
                    // finishing mid-toggle is cheap to rule out.
                    host.notify("Rotate back to 0° to annotate or select text");
                    return;
                }
                let Some((start_x, start_y)) = gesture.start_point() else {
                    return;
                };
                let end_x = start_x + offset_x;
                let end_y = start_y + offset_y;

                let (page, render_w, render_h, page_geom) = {
                    let r = reader.borrow();
                    let page = r.page + page_offset;
                    let (w, h) = picture_for_size.size_request();
                    (page, w.max(0) as u32, h.max(0) as u32, r.geom(page))
                };
                let geom = DragGeometry {
                    render_w,
                    render_h,
                    page: page_geom,
                    start_x,
                    start_y,
                    end_x,
                    end_y,
                };
                if reader.borrow().draw_kind.is_none() {
                    if select_drag_text(&host, &reader, page, &geom) {
                        mark_selection(&host, &reader);
                        render();
                        render_continuous_page(&reader, page);
                        let ctx = MarkCtx {
                            host: host.clone(),
                            reader: reader.clone(),
                            reader_window: reader_window_for_drag.clone(),
                        };
                        show_selection_popover(&ctx, &picture_for_popover, end_x, end_y, page);
                    }
                    return;
                }
                save_drag_annotation(&host, &reader, page, geom);
            });
        }
        picture.add_controller(drag);
    }
}
