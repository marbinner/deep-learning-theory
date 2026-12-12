---
type: definition
kind: object
family: positional-encoding
summary: "FIRE: a learned relative bias on the attention logits — a small multilayer perceptron of the query-to-key distance normalised by the larger of a learnable threshold and the query position, so longer sequences refine the grid."
axis: architecture
source: "[[li2023functional]]"
locator: "Section 3.2, Eq. (4)"
scheme: bias
learned: yes
applied-to: attention-logits
about: ["[[Positional encoding]]"]
review: draft
---

**FIRE** (Functional Interpolation for Relative positions) is a relative [[Positional encoding|positional encoding]] that adds no position vector to the input or to the queries and keys: the only change to an attention layer is a learned bias on the attention logits, as in the [[T5 relative position bias]]. The bias of a query at position $i_{\mathrm{q}}$ and a key at position $j_{\mathrm{k}}$, with $0 \leq j_{\mathrm{k}} \leq i_{\mathrm{q}}$ under a causal mask, is a learned continuous function $g$ — a small multilayer perceptron with parameters $\theta$ — of the relative distance $i_{\mathrm{q}} - j_{\mathrm{k}}$ after a monotonically increasing map $\psi$ has been applied to the distance and to a normaliser that is either the query position or a learnable threshold $n_{\text{thr}}$, whichever is larger:

$$b_{\text{rel}}(i_{\mathrm{q}}, j_{\mathrm{k}}) = g\!\left(\frac{\psi(i_{\mathrm{q}} - j_{\mathrm{k}})}{\psi\bigl(\max\{n_{\text{thr}},\, i_{\mathrm{q}}\}\bigr)}; \theta\right).$$

The input of $g$ lies in $[0, 1]$ whatever the sequence length, because under a causal mask the relative distance is at most the query position: a sequence longer than any seen in training does not push the input of $g$ outside its training domain, it samples the same function on a progressively finer grid — hence *progressive interpolation*. In the source's experiments $\psi$ is $x \mapsto \log(cx + 1)$ with a learnable $c > 0$, applied to both the distance and the normaliser, which amplifies the differences between nearby positions; and the threshold switches the progressive interpolation off for short contexts: for $i_{\mathrm{q}} \leq n_{\text{thr}}$ the distance is normalised by the constant $\psi(n_{\text{thr}})$ instead of by the query position, because the paper attributes the marginal degradation its preliminary experiments found for shorter sequences to the normalisation hiding the actual relative distances. In the source's experiments the MLP has 32 neurons in each hidden layer (Section 4); the two-hidden-layer MLP with a ReLU activation is its default (Appendix B and C.1), and Appendix B.2 also compares a linear layer and a one-hidden-layer MLP. With one attention head the source writes a single-head bias; with $H$ heads the MLP outputs $H$ biases and each head gets its own. The two transformations do not limit the expressive power of FIRE, as the source states (Section 3.2). Theorem 3.1 says more: for any sequence length there are a $\psi$, a threshold and an MLP configuration whose bias equals that of the [[T5 relative position bias]], [[ALiBi]], [[Kerple]] or Sandwich on every causal query-key pair $0 \le j_{\mathrm{k}} \le i_{\mathrm{q}}$ of that length, and the proof is constructive, needing neither an extremely wide nor an extremely deep network.

> [!notation]
> - $i_{\mathrm{q}}$ — the position of the query, from $0$ upwards, which under a causal mask is at least the position of the key and equals the current context length in auto-regressive generation. The source writes `i`.
> - $j_{\mathrm{k}}$ — the position of the key. The source writes `j`.
> - $b_{\text{rel}}(i_{\mathrm{q}}, j_{\mathrm{k}})$ — the bias this encoding adds to the attention logit of the pair, in the position of the bias matrix of Eq. (1) of [[li2023functional]]. The source writes `b(i,j)`.
> - $g$ — the learned function that maps a normalised distance to a bias, an MLP with parameters $\theta$. The source writes `f_\theta`.
> - $\psi$ — the monotonically increasing map applied to the relative distance and to the normaliser; the source suggests a concave one, with a monotonically decreasing slope, so that more capacity goes to local positions, and uses $\psi: x \mapsto \log(cx+1)$ with a learnable $c > 0$ in its experiments. The source writes it `\psi`.
> - $n_{\text{thr}}$ — the learnable threshold of the normaliser, $n_{\text{thr}} > 0$: progressive interpolation is applied when $i_{\mathrm{q}} > n_{\text{thr}}$, and for $i_{\mathrm{q}} \leq n_{\text{thr}}$ the distance is normalised by the constant $\psi(n_{\text{thr}})$. The source writes `L`.

```quote
Our proposed approach FIRE uses a learnable continuous function to map input positions to biases. [...] We propose Progressive Interpolation to address this challenge. Instead of using the raw query-key relative distance as the input to the MLP, we normalize the distance by the query position index. [...] Specifically, we define a learnable threshold $L$ and only apply progressive interpolation when $i>L$. [...] Based on the above, the positional encoding function of FIRE can be formulated as
$$b_{\mathrm{FIRE}}(i,j)=f_{\theta}\left(\frac{\psi(i-j)}{\psi(\max\{L,i\})}\right),$$ (4)
where $\psi:{\mathbb{N}}\to{\mathbb{R}}_{+}$ is monotonically increasing and $L>0$ is a learnable scalar.
```

## Remarks

- The bias enters the pre-softmax logits: the source's Eq. (1) writes the attention of an additive relative encoding as $X W_Q (X W_K)^\top + B$, whose $(i,j)$ entry of $B$ is $b(i,j)$, and lists the [[T5 relative position bias]], [[ALiBi]], Kerple and Sandwich as its variants (Section 2.2); FIRE replaces the fixed form of each of them by the learned $b_{\text{rel}}$ of Eq. (4).
- The normaliser is the query position, not a predefined maximum context length: the source argues that with a predefined length the model would still meet unfamiliar distances beyond it, while the query position corresponds to the current context length in auto-regressive generation, so the input of $g$ stays in $[0, 1]$ for every length (Section 3.1).
- The two transformations do not limit the expressive power of the encoding, as the source states: the log map amplifies the differences among local positions — the source suggests it be concave, "with a monotonically decreasing slope", so that more modelling capacity goes to local positions — and the threshold keeps exact distances for short contexts; the ablations of Appendix B report that both improve the language-model quality and that the full Eq. (4) is the best of the variants.
- The source writes the bias as `b(i,j)` and the MLP as `f_\theta` with `i` and `j` for the positions; this note writes $b_{\text{rel}}$, $g$, $i_{\mathrm{q}}$ and $j_{\mathrm{k}}$, as the paper note [[li2023functional]] does, and $n_{\text{thr}}$ for the source's `L`, because $\sigma$ and `L` are taken elsewhere in the wiki. The activation of the MLP is the [[ReLU]], which the wiki writes $\varphi$.
- A weight-sharing version, FIRE-S, uses the same bias function for all the layers of the model, so the bias is computed once (Section 4.6); the source reports only a slight degradation from sharing, and that FIRE-S is faster than every baseline but no positional encoding.
- The expressiveness theorem — that FIRE can represent T5's relative encoding, ALiBi, Kerple or Sandwich on any given finite length, with some MLP configuration — is a result of the paper, not of this definition; the paper note [[li2023functional]] summarises it and the experiments.
