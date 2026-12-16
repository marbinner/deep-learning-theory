---
type: result
summary: "A linear attention layer stores its associations as one matrix of outer products of keys and values; when more associations are stored than the key space has dimensions, retrieving one key returns a linear combination of several values."
rigor: heuristic
provenance: published
source: "[[schlag2021linear]]"
locator: "Section 4.1, Capacity Limitation"
assumes: ["[[Linear attention model (definition)]]", "[[Associations exceed the key-space dimension]]"]
independent-of: [data, target, objective, algorithm, initialization]
models: ["[[Linear attention model]]"]
about: ["[[Memory for selective recall]]"]
review: draft
---

A [[Linear attention model (definition)|linear attention layer]] writes every association it has seen into the matrix $M$ as a sum of outer products of keys and values, and retrieves by a matrix-vector product. Retrieval of one key then returns the value paired with that key only while the keys are mutually orthogonal: with keys in a space of dimension $d_{\text{dot}}$, there cannot be more than $d_{\text{dot}}$ orthogonal vectors, so once the number of stored associations exceeds $d_{\text{dot}}$ the dot product attends to more than one key and returns a linear combination of their values — a retrieval error. A sequence longer than the key-space dimension therefore can put the model in an overcapacity regime. The source grounds the argument in tensor-product representation theory (Smolensky 1990, Theorems 3.3 and 3.1, on crosstalk and retrieval error) and demonstrates the effect on synthetic retrieval tasks.

```quote
Endlessly adding new associations to a memory of finite size, as in Eq. 17, inevitably will reach a limit. In linear attention, information is stored in a matrix and is retrieved using matrix multiplication (see Eq. 19). As a consequence, to prevent associations from interfering with each other upon retrieval, the respective keys need to be orthogonal. Otherwise, the dot product will attend to more than one key and return a linear combination of values. With keys embedded in a $d_{\text{dot}}$ space, there cannot be more than $d_{\text{dot}}$ orthogonal vectors. That is, storing more than $d_{\text{dot}}$ associations will result in a retrieval error. In linear Transformers, when the length of the sequence is longer than $d_{\text{dot}}$, the model might be in such an overcapacity regime.
```

> [!notation]
> - $d_{\text{dot}}$ — the dimension of the space the keys live in: the number of coordinates a dot product is taken over.

## Derivation

Heuristic, in [[schlag2021linear]], Section 4.1: the write is additive and the retrieval bilinear, so the retrieved value of a key $\hat{c}$ is $\sum_i v_i\, \hat{c}^\top c_i$, with the $c_i$ and $v_i$ the keys and values of [[Linear attention model (definition)]]; the terms of the sum are the stored associations, and the coefficients are their similarities to the query. Orthogonal keys make exactly one coefficient non-zero; beyond $d_{\text{dot}}$ stored keys orthogonality is impossible, and the remaining terms do not vanish. The formal support the source invokes is Smolensky (1990), Theorems 3.3 and 3.1 on crosstalk in tensor-product representations.

## Remarks

- The claim is about the layer as a memory, with the associations written additively; it is not a theorem with a bound on the error. The source itself demonstrates the effect on toy retrieval tasks (their Section 6.1) and reads tensor-product theory for the formal statement.
- The overcapacity observation motivates the delta-rule update of [[schlag2021linear]], Section 4.2, in which the layer can correct the value currently paired with a key instead of only adding to it.
- The softmax attention layer of [[vaswani2017attention]] does not have this exact form: its scores are exponentiated and normalized, and the source contrasts the linear variants' finite matrix memory with the standard Transformer, which stores immutable pairs of key and value vectors by concatenation and so grows its storage with the length of the sequence ([[schlag2021linear]], Section 4.2).
- The source writes the keys as `${\bm{k}}^{(i)}$` and the values as `${\bm{v}}^{(i)}$`; this note uses the keys $c_i$ and values $v_i$ of [[Linear attention model (definition)]].
