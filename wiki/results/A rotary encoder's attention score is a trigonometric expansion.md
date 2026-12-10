---
type: result
summary: The attention score of a rotary-embedding transformer is a trigonometric expansion in the relative distance between two positions, with coefficients built from the query and the key.
rigor: proved
kind: theorem
provenance: published
source: "[[chen2023extending]]"
locator: "Section 2.2, Eq. (3)"
assumes: ["[[Rotary position encoding with a fixed rotary base]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
uses: ["[[Rotary position embedding]]"]
architectures: ["[[Transformers]]"]
about: ["[[Positional encoding]]"]
review: draft
---

Let the model use the [[Rotary position embedding|rotary position embedding]] with a fixed rotary base, as in [[Rotary position encoding with a fixed rotary base]]. Then the self-attention score between a query $\mathbf{q}$ at position $\mathrm{pos}_{\mathrm{q}}$ and a key $\mathbf{k}$ at position $\mathrm{pos}_{\mathrm{k}}$ is

$$a(s) = \mathrm{Re}\left[\sum_{t=0}^{d_{\text{head}}/2-1} h_t\,\mathrm{e}^{\mathrm{i} s\, \omega_t}\right], \qquad s = \mathrm{pos}_{\mathrm{q}} - \mathrm{pos}_{\mathrm{k}},$$

where $s$ is the relative distance and $h_t = (\mathbf{q}_{2t} + \mathrm{i} \mathbf{q}_{2t+1})(\mathbf{k}_{2t} - \mathrm{i} \mathbf{k}_{2t+1})$ are complex coefficients built from the query and the key. The score is therefore a trigonometric expansion in the relative distance, with the fixed basis $\{\mathrm{e}^{\mathrm{i} s\, \omega_t}\}$. The expansion itself is an identity, proved below by substitution. What the source adds to it is an observation, not a theorem: with a head dimension large enough, the family $\{\mathrm{e}^{\mathrm{i} s\, \omega_t}\}$ is a universal approximator that can fit any function, so there exist coefficients — some query and key — for which the score is small on the range of relative distances seen in training, $[0, n_{\text{train}}]$, while taking much larger values beyond it; this is the source's account of why direct extrapolation of the rotary embedding is catastrophic, illustrated by the fitted curves of its Figure 2.

```quote
In fact, if we treat all trigonometric functions as basis functions (i.e, $\phi_{j}(s):=e^{\mathrm{i}s\theta_{j}}$), and think about Eqn. 2 as basis expansion as the following: [...] where $s$ is the positional span between a query and a key and $h_{j}:=(q_{2j}+\mathrm{i}q_{2j+1})(k_{2j}-\mathrm{i}k_{2j+1})$ are complex coefficients depending on $\mathbf{q}$ and $\mathbf{k}$ [...] The underlying reason is that the trigonometric family $\{\phi_{j}\}$ (with sufficiently large $d$) is a universal approximator and can fit any arbitrary functions.
```

> [!notation]
> - $a$ — the rotary self-attention score: the real part of the inner product of the two encoded vectors.
> - $s$ — the relative distance between the positions of a query and a key, $\mathrm{pos}_{\mathrm{q}} - \mathrm{pos}_{\mathrm{k}}$.
> - $h_t$ — the coefficient of the $t$-th basis function in the expansion, built from one query and one key; the source writes `h_j`.
> - $\mathbf{q}$ — the query vector of one attention head.
> - $\mathbf{k}$ — the key vector of one attention head.
> - $\omega_t$ — the $j$-th rotary angle, $\omega_j = c^{-2j/d_{\text{head}}}$.
> - $c$ — the rotary base, the constant of the angles, $10000$ in the original form.
> - $n_{\text{train}}$ — the context length the model was pretrained or fine-tuned at, in tokens.
> - $\mathrm{Re}$ — the real part of a complex number.

## Proof

The expansion is Eq. (3) of [[chen2023extending]], obtained by substituting the definition of the [[Rotary position embedding|rotary position embedding]] into the inner product of the two encoded vectors and taking the real part; the source derives it in Section 2.2 from Eq. (2) of the same section. The proof is of the identity alone: the universal-approximator account that follows it is the source's observation about what training can produce, not part of what is proved.

## Remarks

- The expansion is an identity: it holds for every query, key and position, with no condition on the model beyond the encoding. What the source adds — that with a head dimension large enough the family can fit any function on $[0, n_{\text{train}}]$ while taking much larger values beyond — is an observation about what training can produce, illustrated by the fitted curves of its Figure 2, not a theorem about every trained model.
- The coefficients $h_t$ depend on the query and the key, so the expansion says the score is a function of the relative distance with query- and key-dependent coefficients; it does not say the coefficients are learned to be small on $[0, n_{\text{train}}]$.
- The source uses this account to motivate positional interpolation, which keeps the relative distances inside the trained range.