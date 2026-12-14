# Appendix. Packages

The [author's PDF](https://www.paulgraham.com/lib/paulgraham/onlisp.pdf#page=394) prints this unnumbered appendix at page 381, after chapter 25.

## Names and symbol identities

A package is a mapping from print names to symbols. Two packages can both intern STATUS without sharing a symbol. Importing a symbol preserves that symbol's identity. The current package affects how unqualified token names are resolved by the reader.

## External and internal names

Export the names intended as an interface. A single colon references an exported name; a double colon reaches internal names and may intern a missing name. These conventions help prevent collisions but are not access control or a loading mechanism.

## Worked example

Suppose a sensor package and a report package independently intern STATUS. Their symbols need not compare identical. Importing the sensor's STATUS makes it possible for both packages to refer to the same symbol, but an existing conflicting name must first be resolved explicitly.

## Review questions

Does exporting change a symbol's value? No; it changes accessibility through the package interface.
