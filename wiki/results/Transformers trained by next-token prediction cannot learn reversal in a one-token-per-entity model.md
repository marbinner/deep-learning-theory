---
type: result
summary: A one-layer transformer trained by next-token prediction with SGD on three-token sentences A→B and B←A learns the training direction to near probability 1 while the reversed test direction stays at most 1/M.
rigor: proved
kind: theorem
provenance: published
source: "[[zhu2024reversal]]"
locator: "Theorem 3, Section 4.1"
about: ["[[Reversal curse]]"]
assumes: ["[[Autoregressive next-token objective]]", "[[One-layer transformer without positional encoding]]"]
independent-of: [data, target]
shows: ["[[Reversal curse]]"]
models: []
architectures: ["[[Transformers]]"]
review: draft
---

A one-layer [[One-layer transformer without positional encoding]] with zero initialization is trained by [[Stochastic gradient descent (definition)|SGD]] with batch size 1 on three-token sentences: the training set $\mathcal{D}_{\text{train}}$ holds $\texttt{A}_{i}\to\texttt{B}_{i}$ and $\texttt{B}_{i}\leftarrow\texttt{A}_{i}$ for the first $N_{\text{train}}$ entities, and each further entity appears in the training set in exactly one of the two directions, its reverse left to the test set. Assume $M\gg 100$ and $\frac{1}{M^{0.99}}\ll\eta_{\mathrm{dec}}<1$, and let $t\gtrsim\frac{N\log M}{\eta_{\mathrm{dec}}}$ with $\log t\gtrsim\log(NM/\eta_{\mathrm{dec}})$. Then at time $t$ the model predicts the third token of every training sequence with probability

$$\hat{p}_{t}(x_{3}\mid x_{1},x_{2})\geq 1-(M-1)(M\eta_{\mathrm{dec}}t/N)^{-a_{\mathrm{const}}}\to 1\quad\text{as}\ t\to\infty,$$

for some constant $a_{\mathrm{const}}>0$, while for every test sequence the probability of the reversed answer satisfies $\hat{p}_{t}(x_{3}\mid x_{1},x_{2})\leq 1/M$: the model has learned the direction it was shown and predicts the reverse one no better than a random guess over the vocabulary.

> [!notation]
> - $\hat{p}_{t}(x_{3}\mid x_{1},x_{2})$ — the probability the model gives at time $t$ to the token $x_{3}$ as the third token of the sequence $x_{1},x_{2}$. The source writes this probability as `$p_{\theta(t)}$`; the wiki reserves `$p$` for the number of trainable parameters.
> - $M$ — the size of the vocabulary.
> - $N$ — the number of training sequences in $\mathcal{D}_{\text{train}}$.
> - $\eta_{\mathrm{dec}}$ — the learning rate of the decoder matrix. The source writes `$\eta_{Y}$`, for the matrix $Y$ it reparameterizes.
> - $Y$ — the matrix of the reparameterized one-layer transformer, which holds the decoder logits: the embedding matrix times the transpose of the value matrix, times it again.
> - $a_{\mathrm{const}}$ — a positive constant.

```quote
Assume we run SGD with batch size 1, and assume $M\gg 100$ and $\frac{1}{M^{0.99}}\ll\eta_{Y}<1$. Let $t\gtrsim\frac{N\ln M}{\eta_{Y}}$ denote the time step which also satisfies $\ln t\gtrsim\ln(NM/\eta_{Y})$. For training sequence $(x_{1},x_{2},x_{3})\in\mathcal{D}_{\text{train}}$ at time $t$, we have $\displaystyle p_{\theta(t)}(x_{3}|x_{1},x_{2})\geq 1-(M-1)(M\eta_{Y}t/N)^{-c}\to 1,\quad\text{as}\ \ t\to\infty$ for some constant $c>0$, and for any test sequence $(x_{1},x_{2},x_{3})\in\mathcal{D}_{\text{test}}$ that is not included in the training set $\mathcal{D}_{\text{train}}$, we have $p_{\theta(t)}(x_{3}|x_{1},x_{2})\leq 1/M$.
```

## Proof

The source proves it in Appendix C.1.3, through [[Gradient flow (definition)|gradient flow]]: the lemma before the theorem shows that under SGD with batch size 1 the entry $Y(t)_{x_{1},x_{3}}$ of the decoder matrix grows like $\log(M\eta_{\mathrm{dec}}t/N)$ for a pair seen in the training order while the row's other entries stay at most $-\log(M\eta_{\mathrm{dec}}t/N)/M$, and that every entry of a test sequence's row stays at $0$; the next-token probability then follows from the reparameterized form of the softmax.

## Remarks

- The mechanism is the asymmetry of $Y(t)$: training on $(x_{1},x_{2},x_{3})$ increases $Y(t)_{x_{1},x_{3}}$ and never $Y(t)_{x_{3},x_{1}}$, so the row of $Y(t)$ that sets the logits of the reverse direction receives no gradient signal from the training sequences.
- The zero initialization is what makes the bound $1/M$ exact: without it the initial probabilities are only close to uniform, and the paper does not state what becomes of the bound under a non-zero initialization.
- The paper extends the experiment to multi-layer transformers empirically in its Section 5, but proves the result only for the one-layer model, and only for the setting above: a vocabulary of distinct entity tokens, no positional information beyond the sequence order, and the learning-rate window $1/M^{0.99}\ll\eta_{\mathrm{dec}}<1$.
- Theorem 4 of the same paper shows that direct deduction of $\texttt{A}_{i}\leadsto\texttt{C}_{i}$ stays at probability at most $1/M$ when the two steps are trained separately, while chain-of-thought steps are the paper's suggested remedy for the failure.