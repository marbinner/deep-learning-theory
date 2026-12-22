---
type: result
summary: On sequences with a hidden causal tree, a reduced two-layer attention model trained first on its position matrix and then on its token matrix attends to each token's parent and reaches nearly the smallest possible loss.
rigor: proved
kind: theorem
provenance: published
source: "[[nichani2024transformers]]"
locator: "Theorem 1; number of steps in Appendix D, Corollary 1, Lemma 12 and Section D.7"
assumes: ["[[Random sequences with a latent causal tree]]", "[[Symmetric non-degenerate prior over transition matrices]]", "[[Two attention layers reduced to a position matrix and a token matrix]]", "[[Zero position matrix and a small multiple of the identity as token matrix]]", "[[Cross-entropy with a small constant added to the predicted probabilities]]", "[[Position matrix trained first and token matrix second with exact gradients]]", "[[Effective sequence length far above the alphabet size]]"]
shows: ["[[Induction heads]]"]
proof-uses: ["[[The gradient of the first attention layer is largest at the parent of a token]]"]
architectures: ["[[Transformers]]"]
about: ["[[Training dynamics of attention]]", "[[Birth of an induction head]]", "[[In-context learning]]", "[[Specialization of attention heads]]"]
review: draft
---

Take [[Random sequences with a latent causal tree|random sequences with a latent causal tree]] of length $T$, a [[Symmetric non-degenerate prior over transition matrices|symmetric and non-degenerate prior]] with margin $\gamma$, and an [[Effective sequence length far above the alphabet size|effective length]] $T_{\mathrm{eff}}$ far above the alphabet size $q$. Train [[Two attention layers reduced to a position matrix and a token matrix|two attention layers with a position matrix and a token matrix]] on the [[Cross-entropy with a small constant added to the predicted probabilities|cross-entropy with a small constant $\varepsilon$]]. Start [[Zero position matrix and a small multiple of the identity as token matrix|the position matrix at zero and the token matrix at $\beta_0I_q$]]. [[Position matrix trained first and token matrix second with exact gradients|Train the position matrix first and the token matrix second, with exact gradients]].

Then there are choices of $\varepsilon$, of $\beta_0$ and of the learning rates $\eta_1,\eta_2$ and step numbers $\tau_1,\tau_2$ of the two stages for which the final weights $\hat\theta$ satisfy, for every position $i$ that has a parent $\operatorname{pa}(i)$,

$$a_{i,\operatorname{pa}(i)}\ge 1-O\!\left(\frac1T\right),\qquad \mathcal L(\hat\theta)-\mathcal L^\star\le C\,\frac{\log T}{T_{\mathrm{eff}}^{\,c\gamma}} .$$

Here $a_{ij}$ is the attention of position $i$ to position $j$ in the first layer, and $\mathcal L^\star$ is the smallest possible loss without $\varepsilon$, the mean entropy of the transitions. The constant in $O(1/T)$ depends polynomially on $1/\gamma$ and $q$, as $C$ does. The proof takes $\beta_0$ at most of order $T_{\mathrm{eff}}^{-3/2}$, $\tau_1$ of order $T^2\log T/(\eta_1\beta_0)$, and $\tau_2$ at most of order $T_{\mathrm{eff}}^{1/6}/\eta_2$ up to logarithms, with $\eta_2\le1$.

If the parent of every position is the one before it, the trained layers are a [[Previous token head|previous-token head]] and an [[Induction head|induction head]].

```quote
Assume that the effective sequence length satisfies $T_{\text{eff}}\geq\text{poly}(\gamma^{-1},S)$. There exist $\epsilon,\eta_{1},\eta_{2},\tau_{1},\tau_{2}$ such that the output of Algorithm 1, $\hat{\theta}=(\hat{A}^{(1)},\hat{A}^{(2)})$, satisfies [...] $\mathcal{S}(\hat{A}^{(1)})_{i,p(i)}\geq 1-O\quantity(\frac{1}{T})~\text{for}~i\in\overline{\mathcal{R}},$ [...] for some constant $c>0$ (independent of $\gamma,S$). [...] Algorithm 1 thus approximately minimizes the loss by encoding the adjacency matrix of $\mathcal{G}$ in the first attention layer
```

> [!notation]
> - $T$ — the length of the input sequence.
> - $q$ — the number of symbols in the alphabet.
> - $P$ — the transition matrix of the sequence: $P_{ss'}$ is the probability of the symbol $s'$ after the symbol $s$.
> - $z_i$ — the token at position $i$.
> - $s$ — a symbol of the alphabet; $s'$ is a second one.
> - $a_{ij}$ — the weight with which position $i$ attends to position $j$ in the first layer.
> - $\beta_0$ — the size of the token matrix at the start.
> - $\hat\theta$ — the two matrices at the end of the training.
> - $\mathcal L^\star$ — the mean entropy of a row of the transition matrix, averaged over the prior.
> - $c$ — a positive constant that depends neither on $\gamma$ nor on $q$.
> - $C$ — a constant that depends polynomially on $1/\gamma$ and $q$.

## Proof

Section 5 and Appendix D.

- **First stage.** While the token matrix is $\beta_0I_q$, the gradient on row $i$ of the position matrix is [[The gradient of the first attention layer is largest at the parent of a token|largest at the parent]]. From zero, the entry of the parent takes the lead and keeps it, so its softmax weight grows until it is within order $1/T$ of one.
- **Second stage.** The prior treats all symbols alike, so the exact gradient on the token matrix is always a multiple of $I_q-\tfrac1q\mathbf 1\mathbf 1^\top$. The matrix has one free number. It grows until it is of order $\log T_{\mathrm{eff}}$, where training is stopped. The last position then puts most of its weight on the positions whose parent holds the symbol $z_T$.
- **The loss.** The prediction is close to the empirical frequencies of what followed $z_T$ in the context. These are close to the true row of $P$ because the context is long.

## Remarks

- **What is trained, from where, for how long.** Two matrices are trained, one after the other. The start is one fixed point and not a random draw. The gradient is that of the population loss. The training is stopped at chosen times: the theorem does not say what happens if it goes on, or if both matrices move together. Both bounds on the number of steps are upper bounds that are enough for the proof. They are not shown to be the time that is needed.
- **The number of steps grows faster than $T^2$ at a fixed learning rate.** The starting size $\beta_0$ has to shrink with the effective length. For a Markov chain, where $T_{\mathrm{eff}}=T$, the first stage then takes at least of order $T^{7/2}\log T/\eta_1$ steps.
- **Induction heads are one case.** When the parent is the previous position, the second layer averages over all earlier occurrences of the last token. If the odd positions are inputs and the even ones outputs, each output attends to its input.
- **Positions without a parent.** For them the gradient is nearly zero, and late in the sequence they go on attending almost evenly. The bound on how far they drift grows with the length of the first stage (Lemma 7, Corollary 1).
- **New transition rules.** The trained model also predicts well on any transition matrix whose entries are all at least $\gamma/q$, typical for the prior or not. With probability at least 0.99 over the sequence, the largest error of a predicted probability is at most of the same order as the bound on the loss above (Theorem 2).
- **Finite data is a sketch.** Appendix I outlines the case of $N$ sequences, with $N$ at least of order $T_{\mathrm{eff}}\log T$ for the first stage. With sampled gradients the token matrix no longer keeps its symmetric form. The sketch avoids the question of what then happens: it replaces the second stage by one large step on fresh data.
- **All weights together, in experiments.** The source trains all weights of the [[Disentangled transformer|disentangled transformer]] together, by gradient descent on batches of 1024 sequences from zero, with $q=10$ and $T=20$. The same blocks grow and the others stay small (Figures 2 and 6). Over 20 random trees with $q=3$, the mean attention to the parent is 0.837, with a standard deviation of 0.054 (Appendix C). The learning rate is given as 1 with cosine decay in Section 3.1 and as 0.3 in Appendix C.

> [!notation]
> - $N$ — the number of training sequences in the sketch for finite data.
