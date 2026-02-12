# Startet die volle Umgebung (DB + Backend + Frontend)
dev: db-up
    @echo "🚀 Starting REALM..."
    # 'just' kann Befehle parallel starten, wenn man '&' nutzt
    (cd service && cargo run) & (cd app && bun dev)

# Startet nur die Datenbank im Hintergrund (Docker)
db-up:
    @echo "🐘 Checking Database..."
    podman compose up -d

# Zerstört die Datenbank (für Reset)
db-nuke:
    podman compose down -v

# Setup für den ersten Start auf einem neuen Mac
setup:
    # 1. DB starten
    just db-up
    # 2. Warten bis DB wach ist (simpel)
    sleep 3
    # 3. Tabellen anlegen
    cd service && sqlx migrate run
