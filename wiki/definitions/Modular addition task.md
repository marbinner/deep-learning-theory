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

Fix a prime $P$. A **modular addition task** is a classification task whose examples are ordered pairs $(a, s)$ of residues in $\{0, 1, \dots, P-1\}$, with target $c = a + s \bmod P$. The pair is presented to the model as a sequence of symbols, $a$, $s$ and a separating token, each a separate token, and the model reads its prediction for $c$ at the separating token. The $P^2$ pairs are split into a training set of a fixed fraction and a test set of the rest. Accuracy is the fraction of pairs on which the predicted token is the target.

```quote
We train transformers to perform addition mod $P$. The input to the model is of the form “$a\ b\ \!=$”, where $a$ and $b$ are encoded as $P$-dimensional one-hot vectors, and $=$ is a special token above which we read the output $c$. [...] As there are only $113\cdot 113$ possible pairs, we evaluate test loss and accuracy on all pairs of inputs not used for training.
```

> [!notation]
> - $P$ — the prime modulus: the number of residues.
> - $a$, $s$ — the two residues that form an input pair.
> - $c$ — the target residue, $c = a + s \bmod P$.

## Remarks

The same layout is used for any binary operation, with $c = a \circ s$ in place of the sum. [[power2022grokking]] use it for addition, subtraction, division, a composite of division and subtraction, several bivariate polynomials modulo 97, and the composition of permutations, and [[nanda2023progress]] uses it for addition with $P = 113$ and 30% of the pairs in the training set.
