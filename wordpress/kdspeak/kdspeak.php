<?php
/**
 * Plugin Name: KDSpeak
 * Description: Read Sinhala page text in the visitor's browser with the offline KDSpeak WebAssembly engine.
 * Version: 0.1.0
 * Author: KD Jayakody
 * License: MIT
 * License URI: https://opensource.org/licenses/MIT
 * Requires at least: 6.0
 * Requires PHP: 7.4
 *
 * @package KDSpeak
 */

if (!defined('ABSPATH')) {
    exit;
}

define('KDSPEAK_WP_VERSION', '0.1.0');
define('KDSPEAK_WP_FILE', __FILE__);
define('KDSPEAK_WP_DIR', plugin_dir_path(__FILE__));
define('KDSPEAK_WP_URL', plugin_dir_url(__FILE__));

/**
 * Default settings. Voice files are hosted by the site owner.
 *
 * @return array<string, string>
 */
function kdspeak_wp_defaults()
{
    return array(
        'model_url' => '',
        'config_url' => '',
        'button_label' => 'Listen to this page',
    );
}

/**
 * @return array<string, string>
 */
function kdspeak_wp_settings()
{
    $saved = get_option('kdspeak_wp_settings', array());
    if (!is_array($saved)) {
        $saved = array();
    }
    return array_merge(kdspeak_wp_defaults(), $saved);
}

function kdspeak_wp_activate()
{
    if (get_option('kdspeak_wp_settings') === false) {
        add_option('kdspeak_wp_settings', kdspeak_wp_defaults());
    }
}
register_activation_hook(__FILE__, 'kdspeak_wp_activate');

function kdspeak_wp_admin_menu()
{
    add_options_page(
        'KDSpeak',
        'KDSpeak',
        'manage_options',
        'kdspeak',
        'kdspeak_wp_settings_page'
    );
}
add_action('admin_menu', 'kdspeak_wp_admin_menu');

function kdspeak_wp_register_settings()
{
    register_setting(
        'kdspeak_wp',
        'kdspeak_wp_settings',
        array(
            'type' => 'array',
            'sanitize_callback' => 'kdspeak_wp_sanitize_settings',
            'default' => kdspeak_wp_defaults(),
        )
    );
}
add_action('admin_init', 'kdspeak_wp_register_settings');

/**
 * @param mixed $input Raw settings.
 * @return array<string, string>
 */
function kdspeak_wp_sanitize_settings($input)
{
    $defaults = kdspeak_wp_defaults();
    if (!is_array($input)) {
        return $defaults;
    }
    return array(
        'model_url' => isset($input['model_url']) ? esc_url_raw($input['model_url']) : '',
        'config_url' => isset($input['config_url']) ? esc_url_raw($input['config_url']) : '',
        'button_label' => isset($input['button_label'])
            ? sanitize_text_field($input['button_label'])
            : $defaults['button_label'],
    );
}

function kdspeak_wp_settings_page()
{
    if (!current_user_can('manage_options')) {
        return;
    }
    $settings = kdspeak_wp_settings();
    echo '<div class="wrap"><h1>KDSpeak</h1>';
    echo '<p>Host the MIT voice files on this site. Visitors synthesize speech in their own browser. Post text is not sent to a speech API.</p>';
    echo '<form method="post" action="options.php">';
    settings_fields('kdspeak_wp');
    echo '<table class="form-table" role="presentation">';
    echo '<tr><th scope="row"><label for="kdspeak-model">Voice model URL</label></th><td>';
    echo '<input class="regular-text" id="kdspeak-model" name="kdspeak_wp_settings[model_url]" type="url" value="' . esc_attr($settings['model_url']) . '">';
    echo '<p class="description">Example: <code>si_LK-dilu-medium.onnx</code> from the Dilu MIT voice.</p></td></tr>';
    echo '<tr><th scope="row"><label for="kdspeak-config">Voice config URL</label></th><td>';
    echo '<input class="regular-text" id="kdspeak-config" name="kdspeak_wp_settings[config_url]" type="url" value="' . esc_attr($settings['config_url']) . '">';
    echo '<p class="description">The matching <code>.onnx.json</code> file.</p></td></tr>';
    echo '<tr><th scope="row"><label for="kdspeak-label">Button label</label></th><td>';
    echo '<input class="regular-text" id="kdspeak-label" name="kdspeak_wp_settings[button_label]" type="text" value="' . esc_attr($settings['button_label']) . '"></td></tr>';
    echo '</table>';
    submit_button();
    echo '</form>';
    echo '<p>Add the button with the <code>[kdspeak]</code> shortcode or the KDSpeak block.</p>';
    echo '</div>';
}

function kdspeak_wp_assets_ready()
{
    $worker = KDSPEAK_WP_DIR . 'assets/worker.js';
    $wasm = KDSPEAK_WP_DIR . 'assets/basic/kdspeak_bg.wasm';
    return file_exists($worker) && file_exists($wasm);
}

function kdspeak_wp_enqueue()
{
    if (!kdspeak_wp_assets_ready()) {
        return;
    }
    $settings = kdspeak_wp_settings();
    wp_enqueue_script(
        'kdspeak-wp',
        KDSPEAK_WP_URL . 'assets/kdspeak-wp.js',
        array(),
        KDSPEAK_WP_VERSION,
        true
    );
    wp_localize_script(
        'kdspeak-wp',
        'kdspeakWp',
        array(
            'workerUrl' => KDSPEAK_WP_URL . 'assets/worker.js',
            'modelUrl' => $settings['model_url'],
            'configUrl' => $settings['config_url'],
        )
    );
}
add_action('wp_enqueue_scripts', 'kdspeak_wp_enqueue');

/**
 * @param array<string, string> $atts Shortcode attributes.
 * @return string
 */
function kdspeak_wp_shortcode($atts)
{
    $settings = kdspeak_wp_settings();
    $atts = shortcode_atts(
        array(
            'text' => '',
            'label' => $settings['button_label'],
        ),
        $atts,
        'kdspeak'
    );
    $text = is_string($atts['text']) ? $atts['text'] : '';
    $label = $atts['label'] !== '' ? $atts['label'] : $settings['button_label'];
    $notice = '';
    if (!kdspeak_wp_assets_ready()) {
        $notice = '<p class="kdspeak-notice">KDSpeak WebAssembly files are missing. Run wordpress/sync.sh.</p>';
    } elseif ($settings['model_url'] === '' || $settings['config_url'] === '') {
        $notice = '<p class="kdspeak-notice">Set the KDSpeak voice URLs in Settings → KDSpeak.</p>';
    }
    return $notice . sprintf(
        '<div class="kdspeak-player"><button type="button" class="kdspeak-speak" data-kdspeak-text="%1$s">%2$s</button> <button type="button" class="kdspeak-stop" hidden>Stop</button> <span class="kdspeak-status" role="status" aria-live="polite"></span></div>',
        esc_attr($text),
        esc_html($label)
    );
}
add_shortcode('kdspeak', 'kdspeak_wp_shortcode');

function kdspeak_wp_register_block()
{
    if (!function_exists('register_block_type')) {
        return;
    }
    wp_register_script(
        'kdspeak-wp-block',
        KDSPEAK_WP_URL . 'assets/block.js',
        array('wp-blocks', 'wp-element', 'wp-block-editor'),
        KDSPEAK_WP_VERSION,
        true
    );
    register_block_type(
        'kdspeak/speak',
        array(
            'editor_script' => 'kdspeak-wp-block',
            'render_callback' => 'kdspeak_wp_render_block',
        )
    );
}
add_action('init', 'kdspeak_wp_register_block');

/**
 * @param array<string, mixed> $attributes Block attributes.
 * @return string
 */
function kdspeak_wp_render_block($attributes)
{
    $text = '';
    if (is_array($attributes) && isset($attributes['text']) && is_string($attributes['text'])) {
        $text = $attributes['text'];
    }
    return kdspeak_wp_shortcode(array('text' => $text));
}

function kdspeak_wp_missing_assets_notice()
{
    if (!current_user_can('manage_options') || kdspeak_wp_assets_ready()) {
        return;
    }
    echo '<div class="notice notice-warning"><p>KDSpeak needs the WebAssembly builds. From the repository root run <code>./wordpress/sync.sh</code>.</p></div>';
}
add_action('admin_notices', 'kdspeak_wp_missing_assets_notice');
