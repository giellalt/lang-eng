## Process this file with automake to produce Makefile.in

## Copyright (C) 2011 Samediggi

## This program is free software: you can redistribute it and/or modify
## it under the terms of the GNU General Public License as published by
## the Free Software Foundation, either version 3 of the License, or
## (at your option) any later version.

## This program is distributed in the hope that it will be useful,
## but WITHOUT ANY WARRANTY; without even the implied warranty of
## MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
## GNU General Public License for more details.

## You should have received a copy of the GNU General Public License
## along with this program.  If not, see <http://www.gnu.org/licenses/>.

# build before test
SUBDIRS=. test

####### Source file defs: ########

#! @param GT_TRANSCRIPTIONS_SRCS required, the source files for orthographic
#!        transcriptions.
#GT_TRANSCRIPTIONS_SRCS=clock.lexc date.lexc numbers.lexc
GT_TRANSCRIPTIONS_SRCS=\
		transcriptor-clock-digit2text.lexc \
		transcriptor-date-digit2text.lexc \
		transcriptor-ttsdate-digit2text.lexc \
		transcriptor-numbers-digit2text.lexc
#! @param GT_ABBREV_SRCS required, for abbreviation expansions
GT_ABBREV_SRCS=transcriptor-abbrevs2text.lexc \
		transcriptor-symbols2text.lexc
GT_EMOJIS_SRCS=transcriptor-emoji2text.lexc

GT_TRANSCRIPTIONS_REGEX_SRCS=

GT_CUSTOM_TARGETS=

### BEGIN: Custom build rules: ###

# The dates of text-to-speech are those of transcriptor-date-digit2text.lexc and, from
# transcriptor-ttsdate-digit2text.lexc, years on their own. This puts the second file
# in the place of the line LEXICON Root in the first, whose lexicons it uses:
.generated/transcriptor-ttsdate-digit2text.lexc: \
			transcriptor-date-digit2text.lexc \
			transcriptor-ttsdate-digit2text.lexc $(GENDIR)
	$(AM_V_GEN)$(SED) -e "/^LEXICON Root/r $(srcdir)/transcriptor-ttsdate-digit2text.lexc" \
		-e "/^LEXICON Root/d" $(srcdir)/transcriptor-date-digit2text.lexc > $@

# Deleted after use, or `make docs` makes a page of it:
.INTERMEDIATE: .generated/transcriptor-ttsdate-digit2text.lexc

### END: Custom build rules: ###

include $(top_srcdir)/../giella-core/am-shared/src-transcriptions-dir-include.am

# vim: set ft=automake:
include $(top_srcdir)/../giella-core/am-shared/devtest-include.am
