git init /dev/shm/cliff-sha1
git fast-export --all | git -C /dev/shm/cliff-sha1 fast-import
git-cliff -r /dev/shm/cliff-sha1 "$@"
rm -rf /dev/shm/cliff-sha1