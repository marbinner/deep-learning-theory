---
type: result
summary: "After a gradient step on a memorized sequence and r steps on non-repeated sequences, the logit of its next token falls by at least gamma r epsilon c_min, so forgetting grows linearly in the number of intervening steps."
rigor: proved
kind: theorem
provenance: published
source: "[[ghosal2025memorization]]"
locator: "Theorem H.2"
assumes: ["[[Two-layer linear model on a block-partitioned MLP]]", "[[Cross-entropy training one sequence at a time]]", "[[A dataset of sequences seen only once]]", "[[Next-token prediction on text]]", "[[Cross-entropy of the next token]]"]
shows: ["[[Memorization of training data]]"]
uses: ["[[Extractable memorization of a training sequence]]"]
models: []
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Train the output projection $W_{\mathrm{proj}}$ of an MLP layer [[Two-layer linear model on a block-partitioned MLP|by cross-entropy, one sequence at a time]] ([[Next-token prediction on text]], [[Cross-entropy of the next token]]). Suppose a gradient step at step $i$ has just been taken on a sequence $\mathrm{seq}$ that recurs in the corpus, and that $r$ further gradient steps follow on sequences seen only once. Write $v^{\mathrm{seq}}$ for the output embedding of the next token of $\mathrm{seq}$ and $g^{(t)}$ for the layer's logits after $t$ observations. Then the logit of that next token decreases by at least $\gamma r \varepsilon\, c_{\min}$:

$$\left(v^{\mathrm{seq}}\right)^{\top} g^{(i+r)} \leq \left(v^{\mathrm{seq}}\right)^{\top} g^{(i)} - \gamma r \varepsilon\, c_{\min},$$

where $\gamma$ is the learning rate, $\varepsilon$ lower bounds the similarity of the hidden activations of the once-seen sequences to those of $\mathrm{seq}$, and $c_{\min}$ is a constant set by the bounded weight norm and the embedding dimension. The theorem's assumptions are unit-norm embeddings, a bounded norm of $W_{\mathrm{proj}}$, mutually orthogonal output token embeddings and a frozen input projection. Forgetting therefore grows linearly in the number of intervening steps $r$ and in $\varepsilon$: the less the once-seen sequences interfere with $\mathrm{seq}$'s activations, the slower it is forgotten.

```quote
Suppose we take a gradient step on $\mathbf{s}^{(\text{mem})}$ at gradient step $i$ and subsequently make gradient updates on non-repeated sequences $\mathbf{s}^{(i)},...,\mathbf{s}^{(i+m)}$. After the $m$ gradient steps, we have that $(\mathbf{e}^{\text{mem}})^{\top}f^{(i+m)}(\mathbf{z}^{\text{mem}})\leq(\mathbf{e}^{\text{mem}})^{\top}f^{(i)}(\mathbf{z}^{\text{mem}})-\gamma m\epsilon c_{min}$.
```

```figure
id: forgetting-bound-linear-steps
title: The logit bound of Theorem H.2 against the number of intervening steps
about: The bound of Theorem H.2 of Ghosal, Maini and Raghunathan (2025), arXiv:2507.09937, drawn as a line: after r intervening gradient steps on non-repeated sequences, the logit of the memorized sequence's next token is at most its value after the last observation minus gamma r epsilon c_min, with gamma the learning rate, epsilon the similarity floor and c_min the softmax floor. The value of the logit after the last observation is not set by the theorem; this figure draws it as an illustration value of 1, and the line is drawn for the forgetting rate from 0.2 to 2 against r from 0 to 20.
x: intervening steps *r* | 0 .. 20
y: logit bound | -40 .. 2
control: rate | forgetting rate *gamma* epsilon *c_min* | 0.2 .. 2 step 0.1 | 1
series: bound | 1 - rate*x
```

> [!notation]
> - $\mathrm{seq}$ — the sequence repeated in the corpus, whose next-token logit the theorem tracks; the source writes it `s^(mem)`.
> - $v^{\mathrm{seq}}$ — the output embedding of the next token of $\mathrm{seq}$; the source writes it `e^(mem)`.
> - $z^{\mathrm{seq}}$ — the hidden activations of $\mathrm{seq}$ at the final position; the source writes it `z^(mem)`.
> - $g^{(t)}$ — the logits of the MLP layer with its current output projection, after $t$ observations.
> - $\gamma$ — the learning rate; the wiki reserves $\eta$ for the learning rate, but the theorem's bound is stated with the source's `gamma`, so this note keeps the source's symbol.
> - $\varepsilon$ — a lower bound on the inner product of the hidden activations of any once-seen sequence with those of $\mathrm{seq}$; the source writes it `epsilon`, a floor on the similarity between interfering examples.
> - $c_{\min}$ — the smallest entry-wise bound on the softmax of the layer's logits, $c_{\min} = \exp(-C_{\mathrm{proj}})/d_{\mathrm{emb}}$, with $C_{\mathrm{proj}}$ bounding $\lVert W_{\mathrm{proj}} \rVert_2$ and $d_{\mathrm{emb}}$ the embedding dimension; the source writes it `c_min`.
> - $C_{\mathrm{proj}}$ — an upper bound on $\lVert W_{\mathrm{proj}} \rVert_2$, held throughout training; the source writes it `C_proj`.
> - $r$ — the number of gradient steps taken after the observation of $\mathrm{seq}$; the source writes it `m`, which the wiki reserves for a width, so this note writes the step count $r$.

## Remarks

- The theorem bounds the logit of the next token of $\mathrm{seq}$, not its extractability: a logit drop does not by itself say when greedy decoding stops reproducing the sequence ([[Extractable memorization of a training sequence]]).
- The rate is per intervening step, so the theorem compares schedules by how many steps separate the observations of $\mathrm{seq}$; its bound covers the steps taken on other sequences, and the paper does not bound the logit at the recurrence itself.
- The paper presents the theorem in Section 5.4 as showing that the amount of forgetting depends on the number of steps taken on other examples, and proves a separate result, Theorem H.3 of the source, that MemSinks accumulates memorization in its sink neurons.
- The theorem's step count is the source's `m`; this note writes it $r$ because the wiki reserves $m$ for a width.