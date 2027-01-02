package psp.bt3.conversor;

import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;

/** Lee JSON: Map, List, String, Long, Double, Boolean o null. El de Android no está en un PC, y el motor del actualizador se prueba ahí. */
final class Json {
    private final String s;
    private int p;

    private Json(String s) { this.s = s; }

    static Object leer(String s) {
        Json j = new Json(s);
        Object r = j.valor(0);
        if (j.sigue() != 0)
            throw j.mal();
        return r;
    }

    private IllegalArgumentException mal() { return new IllegalArgumentException("JSON, " + p); }

    /** El siguiente carácter que no es un espacio, sin pasarlo; 0 si no queda nada. */
    private char sigue() {
        while (p < s.length() && " \t\r\n".indexOf(s.charAt(p)) >= 0)
            p++;
        return p < s.length() ? s.charAt(p) : 0;
    }

    private void pide(char c) {
        if (sigue() != c)
            throw mal();
        p++;
    }

    private boolean hay(char c) {
        if (sigue() != c)
            return false;
        p++;
        return true;
    }

    private Object valor(int hondo) {
        if (hondo > 100)
            throw mal();
        char c = sigue();
        if (c == '{') {
            Map<String, Object> r = new HashMap<>();
            p++;
            if (hay('}'))
                return r;
            do {
                sigue();
                String k = texto();
                pide(':');
                r.put(k, valor(hondo + 1));
            } while (hay(','));
            pide('}');
            return r;
        }
        if (c == '[') {
            List<Object> r = new ArrayList<>();
            p++;
            if (hay(']'))
                return r;
            do
                r.add(valor(hondo + 1));
            while (hay(','));
            pide(']');
            return r;
        }
        if (c == '"')
            return texto();
        int de = p;
        while (p < s.length() && (Character.isLetterOrDigit(s.charAt(p)) || "+-.".indexOf(s.charAt(p)) >= 0))
            p++;
        String x = s.substring(de, p);
        switch (x) {
        case "true": return true;
        case "false": return false;
        case "null": return null;
        case "": throw mal();
        }
        if (x.matches("-?\\d{1,18}"))
            return Long.parseLong(x);
        return Double.parseDouble(x);
    }

    private String texto() {
        if (p >= s.length() || s.charAt(p) != '"')
            throw mal();
        StringBuilder r = new StringBuilder();
        for (p++; p < s.length(); ) {
            char c = s.charAt(p++);
            if (c == '"')
                return r.toString();
            if (c != '\\') {
                r.append(c);
                continue;
            }
            if (p >= s.length())
                break;
            c = s.charAt(p++);
            int k = "bfnrt".indexOf(c);
            if (c == 'u') {
                if (p + 4 > s.length())
                    break;
                r.append((char) Integer.parseInt(s.substring(p, p + 4), 16));
                p += 4;
            } else
                r.append(k < 0 ? c : "\b\f\n\r\t".charAt(k));
        }
        throw mal();
    }
}
