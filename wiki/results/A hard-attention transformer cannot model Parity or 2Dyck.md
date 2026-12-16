---
type: result
summary: "Hard-attention transformers cannot model Parity or 2Dyck: an input restriction can be found on which the output depends on at most a constant number of positions, whatever the depth."
rigor: proved
kind: theorem
provenance: published
source: "[[hahn2020theoretical]]"
locator: "Theorem 1 and Corollary 2"
assumes: ["[[Hard attention]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
architectures: ["[[Transformers]]"]
about: ["[[Expressivity of transformers]]"]
review: draft
---

Let a hard-attention transformer be given, of any number of layers and heads, and let a fraction of the input positions be given. Then, for all sufficiently large $n$, there is an input restriction — a fixing of some input symbols to values — that leaves at least that fraction of the positions free and makes the function the transformer computes on the restricted input depend on at most a constant number of positions, a number that does not grow with the input length. Consequently no hard-attention transformer models the language Parity (whether a bitstring has an even number of $1$s): on inputs long enough, the output depends on at most that many positions and so cannot match membership beyond chance. Nor does it model 2Dyck (well-nested brackets of two types): the paper shows it cannot even model the one-bracket-type variant 1Dyck, where the prediction depends only on a bounded number of positions.

```quote
Let any hard attention transformer be given, and let $C\in(0,1)$. Then there is a restriction $\rho$ and an integer $c>0$ such that

$$|\{i\leq n:\rho_{n}(i)=*\}|\geq Cn$$

(for all sufficiently large $n$) and such that the function computed by the transformer on the restricted input depends only on $\leq c$ inputs, independent of input length $n$. [...] Transformers with hard attention cannot model Parity or 2Dyck.
```

## Proof

Theorem 1 and Corollary 2 of [[hahn2020theoretical]]. The restriction is found probabilistically: the authors define, for each position and head, the events that the head's attention pattern lands on a free position in a way that could carry information about it, show these events are sparse and nearly independent, and apply the Lovász Local Lemma to avoid them all at once.

## Remarks

- The theorem holds for every hard-attention transformer at once: no choice of depth, heads, activations or parameter magnitudes escapes it. It is a statement about the asymptotic behaviour as the input length grows.
- The languages are chosen for the proof: Parity depends on every single symbol, and the paper's Remark shows that languages such as `$1^{*}$` and `$a^{n}b^{n}$`, where fixing a few inputs in any part of an input string can force nonmembership, are immune to the depth-reduction argument — a transformer models them perfectly. The method does, however, extend to every language that is sufficiently sensitive: if fixing a fraction `Cn` of its symbols (for any constant $C\in(0,1)$) cannot force a word inside or outside the language, then hard-attention transformers cannot recognize it.
- The result says the transformer's output cannot match membership beyond chance on long inputs; it does not say what a trained transformer does on natural language, where such exact dependencies are rare.
- Soft attention is a different statement: see [[A soft-attention transformer converges to chance on Parity and stays separated on 2Dyck]].

> [!notation]
> - $C$ — the constant in $(0,1)$ that fixes the fraction `Cn` of input symbols the restriction leaves free, as in the source's statement of the depth reduction.
