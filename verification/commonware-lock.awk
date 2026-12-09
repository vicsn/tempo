# Extract the registry identities of the Commonware packages from Cargo.lock.
function emit() {
    if (name ~ /^"commonware-/) print name, version, source, checksum
}
/^\[\[/ { emit(); name = version = source = checksum = "" }
/^name = / { name = $3 }
/^version = / { version = $3 }
/^source = / { source = $3 }
/^checksum = / { checksum = $3 }
END { emit() }
