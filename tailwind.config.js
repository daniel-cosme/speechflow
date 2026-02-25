/** @type {import('tailwindcss').Config} */
module.exports = {
    content: {
        files: ["*.html", "./src/**/*.rs"],
    },
    theme: {
        extend: {
            colors: {
                blue: {
                    50: "#EFF6FF",
                    100: "#DBEAFE",
                    200: "#BFDBFE",
                    400: "#60A5FA",
                    500: "#3B82F6",
                    600: "#2563EB",
                    700: "#1D4ED8",
                    900: "#1E3A5F",
                },
                slate: {
                    50: "#F8FAFC",
                    100: "#F1F5F9",
                    200: "#E2E8F0",
                    300: "#CBD5E1",
                    400: "#94A3B8",
                    500: "#64748B",
                    600: "#475569",
                    700: "#334155",
                    800: "#1E293B",
                    900: "#0F172A",
                },
                green: {
                    100: "#DCFCE7",
                    500: "#22C55E",
                    600: "#16A34A",
                },
                amber: {
                    100: "#FEF9C3",
                    500: "#F59E0B",
                },
                red: {
                    100: "#FEE2E2",
                    500: "#EF4444",
                },
                purple: {
                    100: "#F3E8FF",
                    500: "#A855F7",
                },
            },
            fontSize: {
                xs: "11px",
                sm: "13px",
                base: "14px",
                lg: "16px",
                xl: "18px",
            },
            spacing: {
                "sidebar-w": "240px",
                "header-h": "60px",
            },
            borderRadius: {
                DEFAULT: "10px",
                lg: "16px",
            },
            boxShadow: {
                sm: "0 1px 3px rgba(0,0,0,.06), 0 1px 2px rgba(0,0,0,.04)",
                DEFAULT: "0 4px 12px rgba(0,0,0,.08)",
                lg: "0 10px 30px rgba(0,0,0,.12)",
            },
            fontFamily: {
                sans: ["'DM Sans'", "sans-serif"],
                mono: ["'DM Mono'", "monospace"],
            },
        },
    },
    plugins: [],
};
