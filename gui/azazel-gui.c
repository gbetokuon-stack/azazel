#include <gtk/gtk.h>
#include <webkit2/webkit2.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
#include <limits.h>
#include <sys/stat.h>
#include <sys/types.h>

static void ensure_config_dir(char *out_dir, size_t max_len) {
    const char *home = getenv("HOME");
    if (!home) home = "/tmp";
    char *parent = g_strdup_printf("%s/.config", home);
    char *cfg = g_strdup_printf("%s/.config/azazel", home);
    char *profiles = g_strdup_printf("%s/profiles", cfg);
    mkdir(parent, 0700);
    mkdir(cfg, 0700);
    mkdir(profiles, 0700);
    g_strlcpy(out_dir, cfg, max_len);
    g_free(parent);
    g_free(cfg);
    g_free(profiles);
}

static void json_escape(const char *src, char *dst, size_t max_len) {
    size_t j = 0;
    for (size_t i = 0; src[i] && j + 6 < max_len; i++) {
        unsigned char c = (unsigned char)src[i];
        if (c == '\\' || c == '"') { dst[j++] = '\\'; dst[j++] = (char)c; }
        else if (c == '\n' || c == '\r') { continue; }
        else if (c >= 32) { dst[j++] = (char)c; }
    }
    dst[j] = '\0';
}

static void run_first_line(const char *cmd, char *out, size_t max_len) {
    out[0] = '\0';
    FILE *fp = popen(cmd, "r");
    if (!fp) return;
    if (fgets(out, (int)max_len, fp)) {
        size_t len = strlen(out);
        while (len > 0 && (out[len - 1] == '\n' || out[len - 1] == '\r')) out[--len] = '\0';
    }
    pclose(fp);
}

static char *read_file_text(const char *path) {
    FILE *fp = fopen(path, "rb");
    if (!fp) return NULL;
    fseek(fp, 0, SEEK_END);
    long sz = ftell(fp);
    if (sz < 0) { fclose(fp); return NULL; }
    fseek(fp, 0, SEEK_SET);
    char *buf = malloc((size_t)sz + 1);
    if (!buf) { fclose(fp); return NULL; }
    size_t rd = fread(buf, 1, (size_t)sz, fp);
    buf[rd] = '\0';
    fclose(fp);
    return buf;
}

static char *build_system_json(void) {
    char cfg_dir[PATH_MAX];
    ensure_config_dir(cfg_dir, sizeof(cfg_dir));
    char *acc_path = g_strdup_printf("%s/accounts.json", cfg_dir);

    char *saved_accounts = read_file_text(acc_path);
    g_free(acc_path);
    if (!saved_accounts || strlen(saved_accounts) < 2) {
        free(saved_accounts);
        saved_accounts = strdup("null");
    }

    size_t cap = 32768 + strlen(saved_accounts);
    char *buf = malloc(cap);
    if (!buf) { free(saved_accounts); return strdup("{}"); }
    size_t off = 0;

    char cwd[PATH_MAX] = ".";
    if (!getcwd(cwd, sizeof(cwd))) strcpy(cwd, ".");
    char host[128] = "linux";
    gethostname(host, sizeof(host));
    char cwd_esc[PATH_MAX * 2];
    json_escape(cwd, cwd_esc, sizeof(cwd_esc));

    char cfg_esc[PATH_MAX * 2];
    json_escape(cfg_dir, cfg_esc, sizeof(cfg_esc));

    off += (size_t)snprintf(buf + off, cap - off,
        "{\"cwd\":\"%s\",\"host\":\"%s\",\"configDir\":\"%s\",\"savedState\":%s,\"agents\":[",
        cwd_esc, host, cfg_esc, saved_accounts);
    free(saved_accounts);

    const char *agents[] = {"claude", "codex", "gemini", "git", "rustc", "cargo", "node", "python3", "docker"};
    size_t n_agents = sizeof(agents) / sizeof(agents[0]);
    for (size_t i = 0; i < n_agents; i++) {
        char cmd[256], ver[256], esc[512];
        snprintf(cmd, sizeof(cmd), "%s --version 2>/dev/null | head -n1", agents[i]);
        run_first_line(cmd, ver, sizeof(ver));
        int ok = ver[0] != '\0';
        json_escape(ok ? ver : "not found", esc, sizeof(esc));
        if (strlen(esc) > 36) { esc[33] = '.'; esc[34] = '.'; esc[35] = '.'; esc[36] = '\0'; }
        off += (size_t)snprintf(buf + off, cap - off,
            "%s{\"name\":\"%s\",\"installed\":%s,\"version\":\"%s\"}",
            i ? "," : "", agents[i], ok ? "true" : "false", esc);
    }

    off += (size_t)snprintf(buf + off, cap - off, "],\"worktrees\":[");

    FILE *fp = popen("git worktree list --porcelain 2>/dev/null", "r");
    int count = 0;
    if (fp) {
        char line[1024], path[512] = "", commit[32] = "--------", branch[128] = "detached";
        while (fgets(line, sizeof(line), fp)) {
            line[strcspn(line, "\r\n")] = '\0';
            if (strncmp(line, "worktree ", 9) == 0) {
                if (path[0]) {
                    char pe[1024], be[256];
                    json_escape(path, pe, sizeof(pe));
                    json_escape(branch, be, sizeof(be));
                    off += (size_t)snprintf(buf + off, cap - off,
                        "%s{\"path\":\"%s\",\"branch\":\"%s\",\"commit\":\"%s\"}",
                        count ? "," : "", pe, be, commit);
                    count++;
                }
                g_strlcpy(path, line + 9, sizeof(path));
                g_strlcpy(commit, "--------", sizeof(commit));
                g_strlcpy(branch, "detached", sizeof(branch));
            } else if (strncmp(line, "HEAD ", 5) == 0) {
                g_strlcpy(commit, line + 5, 9);
            } else if (strncmp(line, "branch refs/heads/", 18) == 0) {
                g_strlcpy(branch, line + 18, sizeof(branch));
            }
        }
        if (path[0]) {
            char pe[1024], be[256];
            json_escape(path, pe, sizeof(pe));
            json_escape(branch, be, sizeof(be));
            off += (size_t)snprintf(buf + off, cap - off,
                "%s{\"path\":\"%s\",\"branch\":\"%s\",\"commit\":\"%s\"}",
                count ? "," : "", pe, be, commit);
            count++;
        }
        pclose(fp);
    }

    if (count == 0) {
        off += (size_t)snprintf(buf + off, cap - off,
            "{\"path\":\"%s\",\"branch\":\"no-git-repo\",\"commit\":\"--------\"}", cwd_esc);
    }

    snprintf(buf + off, cap - off, "]}");
    return buf;
}

static void launch_terminal_login(const char *provider, const char *profile_id) {
    char cfg_dir[PATH_MAX];
    ensure_config_dir(cfg_dir, sizeof(cfg_dir));

    /* Sanitize profile_id to safe [a-zA-Z0-9_-] */
    char safe_id[64];
    size_t j = 0;
    for (size_t i = 0; profile_id[i] && j + 1 < sizeof(safe_id); i++) {
        char c = profile_id[i];
        if ((c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z') ||
            (c >= '0' && c <= '9') || c == '-' || c == '_') {
            safe_id[j++] = c;
        }
    }
    safe_id[j] = '\0';
    if (!safe_id[0]) g_strlcpy(safe_id, "default", sizeof(safe_id));

    char *profile_dir = g_strdup_printf("%s/profiles/%s", cfg_dir, safe_id);
    mkdir(profile_dir, 0700);

    char *inner_cmd = NULL;
    if (strcmp(provider, "antigravity") == 0) {
        inner_cmd = g_strdup_printf(
            "echo '=== AZAZEL Isolated Antigravity Login (%s) ==='; "
            "echo 'Profile dir: %s'; "
            "export HOME='%s'; "
            "if command -v agy >/dev/null 2>&1; then agy login; "
            "elif command -v antigravity >/dev/null 2>&1; then antigravity; "
            "else echo 'agy/antigravity CLI not found in PATH. Use API Key mode in AZAZEL or sign in inside Antigravity.'; fi; "
            "echo; read -p 'Press Enter to close...' _",
            safe_id, profile_dir, profile_dir);
    } else if (strcmp(provider, "claude") == 0) {
        inner_cmd = g_strdup_printf(
            "echo '=== AZAZEL Isolated Claude Login (%s) ==='; "
            "echo 'Profile dir: %s'; "
            "export CLAUDE_CONFIG_DIR='%s'; "
            "if command -v claude >/dev/null 2>&1; then claude auth login || claude; "
            "else echo 'claude CLI not found in PATH.'; fi; "
            "echo; read -p 'Press Enter to close...' _",
            safe_id, profile_dir, profile_dir);
    } else if (strcmp(provider, "codex") == 0) {
        inner_cmd = g_strdup_printf(
            "echo '=== AZAZEL Isolated Codex Login (%s) ==='; "
            "echo 'Profile dir: %s'; "
            "export CODEX_HOME='%s'; "
            "if command -v codex >/dev/null 2>&1; then codex login; "
            "else echo 'codex CLI not found in PATH.'; fi; "
            "echo; read -p 'Press Enter to close...' _",
            safe_id, profile_dir, profile_dir);
    } else if (strcmp(provider, "gemini") == 0) {
        inner_cmd = g_strdup_printf(
            "echo '=== AZAZEL Isolated Gemini Login (%s) ==='; "
            "echo 'Profile dir: %s'; "
            "export HOME='%s'; "
            "if command -v gemini >/dev/null 2>&1; then gemini; "
            "else echo 'gemini CLI not found in PATH.'; fi; "
            "echo; read -p 'Press Enter to close...' _",
            safe_id, profile_dir, profile_dir);
    } else {
        inner_cmd = g_strdup_printf(
            "echo '=== AZAZEL API Key Profile (%s) ==='; "
            "echo 'Use the Add Account modal to paste your API key.'; "
            "echo; read -p 'Press Enter to close...' _",
            safe_id);
    }

    char *launch = g_strdup_printf(
        "(gnome-terminal -- bash -lc \"%s\" || x-terminal-emulator -e bash -lc \"%s\" || xterm -e bash -lc \"%s\") >/dev/null 2>&1 &",
        inner_cmd, inner_cmd, inner_cmd);
    int rc = system(launch);
    (void)rc;
    g_free(launch);
    g_free(inner_cmd);
    g_free(profile_dir);
}

static void on_js_message(WebKitUserContentManager *mgr, WebKitJavascriptResult *res, gpointer user_data) {
    (void)mgr;
    (void)user_data;
    JSCValue *val = webkit_javascript_result_get_js_value(res);
    if (!val || !jsc_value_is_string(val)) return;

    char *raw = jsc_value_to_string(val);
    if (!raw) return;

    /* Simple prefix protocol: "SAVE:<json>" | "ENV:<shell_lines>" | "LOGIN:<provider>:<id>" */
    char cfg_dir[PATH_MAX];
    ensure_config_dir(cfg_dir, sizeof(cfg_dir));

    if (strncmp(raw, "SAVE:", 5) == 0) {
        char *path = g_strdup_printf("%s/accounts.json", cfg_dir);
        FILE *fp = fopen(path, "wb");
        if (fp) {
            fputs(raw + 5, fp);
            fclose(fp);
            chmod(path, 0600);
        }
        g_free(path);
    } else if (strncmp(raw, "ENV:", 4) == 0) {
        char *path = g_strdup_printf("%s/active.env", cfg_dir);
        FILE *fp = fopen(path, "wb");
        if (fp) {
            fputs(raw + 4, fp);
            fclose(fp);
            chmod(path, 0600);
        }
        g_free(path);
    } else if (strncmp(raw, "LOGIN:", 6) == 0) {
        const char *payload = raw + 6;
        const char *colon = strchr(payload, ':');
        if (colon) {
            char provider[32];
            size_t plen = (size_t)(colon - payload);
            if (plen >= sizeof(provider)) plen = sizeof(provider) - 1;
            memcpy(provider, payload, plen);
            provider[plen] = '\0';
            launch_terminal_login(provider, colon + 1);
        }
    }

    g_free(raw);
}

static char *load_html_with_data(const char *html_path) {
    char *raw = read_file_text(html_path);
    if (!raw) return NULL;

    const char *marker = "/*__AZAZEL_DATA__*/";
    char *pos = strstr(raw, marker);
    if (!pos) return raw;
    char *end_obj = strstr(pos, "};");
    if (!end_obj) return raw;

    char *json = build_system_json();
    size_t prefix_len = (size_t)(pos - raw);
    size_t suffix_off = (size_t)(end_obj - raw) + 1;
    size_t total = prefix_len + strlen(json) + strlen(raw + suffix_off) + 1;

    char *out = malloc(total);
    if (!out) { free(json); return raw; }
    memcpy(out, raw, prefix_len);
    strcpy(out + prefix_len, json);
    strcat(out + prefix_len, raw + suffix_off);

    free(json);
    free(raw);
    return out;
}

int main(int argc, char **argv) {
    g_set_prgname("azazel-gui");
    g_set_application_name("AZAZEL");
    gtk_init(&argc, &argv);

    char exe_dir[PATH_MAX] = ".";
    ssize_t n = readlink("/proc/self/exe", exe_dir, sizeof(exe_dir) - 1);
    if (n > 0) {
        exe_dir[n] = '\0';
        char *slash = strrchr(exe_dir, '/');
        if (slash) *slash = '\0';
    }

    char html_path[PATH_MAX], icon_path[PATH_MAX];
    snprintf(html_path, sizeof(html_path), "%s/index.html", exe_dir);
    snprintf(icon_path, sizeof(icon_path), "%s/azazel.svg", exe_dir);

    GtkWidget *window = gtk_window_new(GTK_WINDOW_TOPLEVEL);
    gtk_window_set_title(GTK_WINDOW(window), "AZAZEL — Hell-Goat Agent Suite");
    gtk_window_set_default_size(GTK_WINDOW(window), 1320, 820);
    gtk_window_set_position(GTK_WINDOW(window), GTK_WIN_POS_CENTER);
    gtk_window_set_default_icon_from_file(icon_path, NULL);
    gtk_window_set_icon_from_file(GTK_WINDOW(window), icon_path, NULL);

    GtkCssProvider *css = gtk_css_provider_new();
    gtk_css_provider_load_from_data(css, "window { background-color: #050403; }", -1, NULL);
    gtk_style_context_add_provider_for_screen(
        gdk_screen_get_default(), GTK_STYLE_PROVIDER(css), GTK_STYLE_PROVIDER_PRIORITY_APPLICATION);
    g_object_unref(css);

    g_signal_connect(window, "destroy", G_CALLBACK(gtk_main_quit), NULL);

    WebKitUserContentManager *ucm = webkit_user_content_manager_new();
    g_signal_connect(ucm, "script-message-received::azazel", G_CALLBACK(on_js_message), NULL);
    webkit_user_content_manager_register_script_message_handler(ucm, "azazel");

    WebKitWebView *webview = WEBKIT_WEB_VIEW(webkit_web_view_new_with_user_content_manager(ucm));
    GdkRGBA bg = {0.02, 0.015, 0.01, 1.0};
    webkit_web_view_set_background_color(webview, &bg);
    WebKitSettings *settings = webkit_web_view_get_settings(webview);
    webkit_settings_set_enable_webgl(settings, TRUE);
    webkit_settings_set_hardware_acceleration_policy(
        settings, WEBKIT_HARDWARE_ACCELERATION_POLICY_ALWAYS);

    char *html = load_html_with_data(html_path);
    if (html) {
        webkit_web_view_load_html(webview, html, "file:///");
        free(html);
    } else {
        char uri[PATH_MAX + 16];
        snprintf(uri, sizeof(uri), "file://%s", html_path);
        webkit_web_view_load_uri(webview, uri);
    }

    gtk_container_add(GTK_CONTAINER(window), GTK_WIDGET(webview));
    gtk_widget_show_all(window);
    gtk_main();
    return 0;
}
