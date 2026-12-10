---
type: result
summary: A soft-attention transformer on Parity converges to unigram chance-level cross-entropy as the input length grows, and on 2Dyck stays at least a constant above the optimal cross-entropy.
rigor: proved
kind: theorem
provenance: published
source: "[[hahn2020theoretical]]"
locator: "Theorem 6"
assumes: ["[[Soft attention]]"]
independent-of: [initialization, objective, algorithm]
architectures: ["[[Transformers]]"]
about: ["[[Expressivity of transformers]]"]
review: draft
---

Let a soft-attention transformer predict the next symbol of a string drawn from a two-state automaton for Parity — predicting from the alphabet of $0$, $1$ and an EndOfSequence symbol — or from a probabilistic context-free grammar for 2Dyck — predicting from the alphabet of the two bracket types and an EndOfSequence symbol — as the input length grows. Then its cross-entropy on predicting the next symbol converges to the unigram chance level on Parity, and on 2Dyck it stays at least a constant $c > 0$ above the optimal cross-entropy. The mechanism is that exchanging one input symbol changes the decoder-layer activations by only $O(1/n)$ (Lemma 5 of the source), so a Lipschitz prediction head cannot separate inputs that differ in one symbol once the input is long.

```quote
Let a soft attention transformer be given for Parity or 2Dyck. As $n\rightarrow\infty$, cross-entropy on predicting the next symbol converges to unigram chance level (Parity), or is at least separated from the optimal cross-entropy by some constant $\epsilon>0$ (2Dyck).
```

## Proof

Theorem 6 of [[hahn2020theoretical]], built on Lemma 5: swapping one input symbol moves the final activation by $O(1/n)$ with constants depending on the parameter matrices, so for long inputs two inputs that differ in one symbol — and that differ in membership — are mapped to activations that a Lipschitz prediction head cannot separate by more than a vanishing amount.

## Remarks

- The result is asymptotic in the input length: for every bound on the length, a transformer with enough heads, layers or parameter norms is perfect below the bound (Section 7 of the source). It limits how the resources must grow with the length, not what is possible at one length.
- The proof needs the number of layers fixed independently of the input length: the bound on the influence of one input symbol, $O(1/n)$, carries constants that depend on the norms of the parameter matrices and on the number of layers, so the argument needs a depth that does not grow with $n$ (Section 6 of the source).
- The prediction head is assumed Lipschitz in the final activations; the paper gives a ReLU MLP with a softmax output as an example of such a head.
- The distributions are the source's: a two-state automaton for Parity, with termination probability $p$ once the number of $1$s so far is even, and a probabilistic context-free grammar for 2Dyck, expanding `S→(S)S` or `S→[S]S` with probability $p/2$ each and to the empty string with probability $1-p$; the prediction alphabets include an EndOfSequence symbol, and the theorem is about predicting the next symbol under them.
- For hard attention the limitation is stronger and not asymptotic in cross-entropy: see [[A hard-attention transformer cannot model Parity or 2Dyck]].

> [!notation]
> - $c$ — the constant separation from the optimal cross-entropy that the theorem keeps on 2Dyck.
