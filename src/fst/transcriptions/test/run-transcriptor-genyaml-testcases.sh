#!/bin/bash

# Tests each transcriptor that has a yaml file here. The file NAME_TRANSCRIPTOR.gen.yaml
# tests ../TRANSCRIPTOR.lookup.hfstol, and lists everything that it gives for each
# input: a missing form and an extra form are both errors.

# ensure that we are ran from make or setup properly
if test -z "$srcdir" ; then
    echo "srcdir= not set, this must be run from make or set srcdir=."
    exit 2
fi
if test -z "$GIELLA_CORE" ; then
    echo "GIELLA_CORE= must point to giella-core"
    exit 2
fi
relpath="$GIELLA_CORE/scripts/"
testrunner="$relpath/run-yaml-testcases.sh"
if ! test -x "$testrunner" ; then
    echo "missing test runner in $testrunner"
    exit 77
fi

fails=0
for yaml in "$srcdir"/*.gen.yaml ; do
    transducer=$(basename "$yaml" .gen.yaml)
    transducer=${transducer#*_}
    "$testrunner" "$transducer" . hfst "$relpath" "$srcdir" gen
    rv=$?
    if test $rv == 77 ; then
        exit 77
    elif test $rv -gt 0 ; then
        fails=1
    fi
done
exit $fails
