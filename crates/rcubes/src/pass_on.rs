//! The methods that a widget round one content only passes on.

/// Without names all of them, else those that are named. The content is the first child.
macro_rules! pass_on {
    () => {
        pass_on!(children, size, layout, mouse_interaction, overlay);
    };

    ($first:ident, $($more:ident),+) => {
        pass_on!($first);
        pass_on!($($more),+);
    };

    (children) => {
        fn children(&self) -> Vec<iced_core::widget::Tree> {
            vec![iced_core::widget::Tree::new(&self.content)]
        }
    };

    (size) => {
        fn size(&self) -> iced_core::Size<iced_core::Length> {
            self.content.as_widget().size()
        }

        fn size_hint(&self) -> iced_core::Size<iced_core::Length> {
            self.content.as_widget().size_hint()
        }
    };

    (layout) => {
        fn layout(
            &mut self,
            tree: &mut iced_core::widget::Tree,
            renderer: &Renderer,
            limits: &iced_core::layout::Limits,
        ) -> iced_core::layout::Node {
            let content = self.content.as_widget_mut();
            content.layout(&mut tree.children[0], renderer, limits)
        }
    };

    (operate) => {
        fn operate(
            &mut self,
            tree: &mut iced_core::widget::Tree,
            layout: iced_core::Layout<'_>,
            renderer: &Renderer,
            operation: &mut dyn iced_core::widget::Operation,
        ) {
            let content = self.content.as_widget_mut();
            content.operate(&mut tree.children[0], layout, renderer, operation);
        }
    };

    (update) => {
        fn update(
            &mut self,
            tree: &mut iced_core::widget::Tree,
            event: &iced_core::Event,
            layout: iced_core::Layout<'_>,
            cursor: iced_core::mouse::Cursor,
            renderer: &Renderer,
            clipboard: &mut dyn iced_core::Clipboard,
            shell: &mut iced_core::Shell<'_, Message>,
            viewport: &iced_core::Rectangle,
        ) {
            let content = self.content.as_widget_mut();
            content.update(
                &mut tree.children[0],
                event,
                layout,
                cursor,
                renderer,
                clipboard,
                shell,
                viewport,
            );
        }
    };

    (mouse_interaction) => {
        fn mouse_interaction(
            &self,
            tree: &iced_core::widget::Tree,
            layout: iced_core::Layout<'_>,
            cursor: iced_core::mouse::Cursor,
            viewport: &iced_core::Rectangle,
            renderer: &Renderer,
        ) -> iced_core::mouse::Interaction {
            let content = self.content.as_widget();
            content.mouse_interaction(&tree.children[0], layout, cursor, viewport, renderer)
        }
    };

    (draw) => {
        fn draw(
            &self,
            tree: &iced_core::widget::Tree,
            renderer: &mut Renderer,
            theme: &iced_core::Theme,
            style: &iced_core::renderer::Style,
            layout: iced_core::Layout<'_>,
            cursor: iced_core::mouse::Cursor,
            viewport: &iced_core::Rectangle,
        ) {
            let child = &tree.children[0];
            let content = self.content.as_widget();
            content.draw(child, renderer, theme, style, layout, cursor, viewport);
        }
    };

    (overlay) => {
        fn overlay<'b>(
            &'b mut self,
            tree: &'b mut iced_core::widget::Tree,
            layout: iced_core::Layout<'b>,
            renderer: &Renderer,
            viewport: &iced_core::Rectangle,
            moved: iced_core::Vector,
        ) -> Option<iced_core::overlay::Element<'b, Message, iced_core::Theme, Renderer>> {
            let content = self.content.as_widget_mut();
            content.overlay(&mut tree.children[0], layout, renderer, viewport, moved)
        }
    };
}
