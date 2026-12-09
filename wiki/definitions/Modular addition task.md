---
type: definition
kind: object
summary: The classification task of predicting a sum of two residues modulo a prime, with the symbols given as unrelated tokens.
axis: [data, target]
source: "[[nanda2023progress]]"
locator: "Section 3"
about: ["[[Grokking]]"]
review: draft
---

Fix a prime $P$. A **modular addition task** is a classification task whose examples are ordered pairs $(a, s)$ of residues in $\{0, 1, \dots, P-1\}$, with target $c = a + s \bmod P$. The pair is presented to the model as a sequence of symbols, $a$, $s$ and a separating token, each a separate token, and the model reads its prediction for $c$ at the separating token. The $P^2$ pairs are split at random into a training set of a fixed fraction and a test set of the rest. Accuracy is the fraction of pairs on which the predicted token is the target.

> [!notation]
> - $P$ — the prime modulus: the number of residues.
> - $a$, $s$ — the two residues that form an input pair.
> - $c$ — the target residue, $c = a + s \bmod P$.

## Remarks

The same layout is used for any binary operation, with $c = a \circ s$ in place of the sum. [[power2022grokking]] use it for addition, subtraction, multiplication, division and composite operations modulo 97, and for the composition of permutations, and [[nanda2023progress]] uses it for addition with $P = 113$ and 30% of the pairs in the training set.
