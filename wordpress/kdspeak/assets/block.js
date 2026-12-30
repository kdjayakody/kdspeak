(function (blocks, element, blockEditor) {
  const el = element.createElement;
  blocks.registerBlockType("kdspeak/speak", {
    title: "KDSpeak",
    icon: "controls-volumeon",
    category: "widgets",
    attributes: {
      text: { type: "string", default: "" },
    },
    edit: function (props) {
      return el(
        "div",
        blockEditor.useBlockProps(),
        el("p", null, "KDSpeak reads this text in the visitor's browser. Leave the text empty to read the post."),
        el(blockEditor.PlainText, {
          value: props.attributes.text,
          placeholder: "Optional Sinhala text",
          onChange: function (text) {
            props.setAttributes({ text: text });
          },
        })
      );
    },
    save: function () {
      return null;
    },
  });
})(window.wp.blocks, window.wp.element, window.wp.blockEditor);
