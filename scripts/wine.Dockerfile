# Runs the Windows build during release tests. Used only by scripts/release.sh.
FROM debian:stable-slim
RUN apt-get update \
 && apt-get install -y --no-install-recommends wine wine64 \
 && rm -rf /var/lib/apt/lists/*
# Without a UTF-8 locale, Wine cannot create files with accented names.
ENV LANG=C.UTF-8 WINEDEBUG=-all
RUN wineboot --init && wineserver --wait
