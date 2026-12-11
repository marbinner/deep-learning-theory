---
type: result
summary: An over-squashing bound for multi-head attention shows that attention sinks control the sensitivity of one token's representation to another, which the source reads as set by depth, heads and context length.
rigor: proved
kind: theorem
provenance: published
source: "[[barbero2025why]]"
locator: "Section 3.1, Theorem 3.2, with the proof in Appendix D"
assumes: ["[[Causal attention mask]]", "[[Sub-multiplicative matrix norms]]", "[[Queries and keys independent of the values]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
uses: ["[[Scaled dot-product attention]]"]
architectures: ["[[Transformers]]"]
about: ["[[Attention sinks]]"]
review: draft
---

Let the transformer have $L$ layers, each with $h$ heads, every layer with a Lipschitz constant at most $C_{\mathrm{lip}}$, and the queries and keys of every layer independent of the values under matrix norms that are sub-multiplicative. For any two tokens $i$ and $j$ with $i$ visible to $j$, the sensitivity of the layer-$L$ representation of $j$ to the layer-$0$ representation of $i$ is at most $C_{\mathrm{lip}}^L$ times the sum over all causal paths from $i$ to $j$ of the products, along the path, of the total attention of each step — the attention of every head of the layer added, plus the diagonal term $1/h$ for the self-step. The paper writes the product for a path $i \to k_1 \to \dots \to k_{L-1} \to j$ top-down, layer $L$ first, and reads each factor from the query of the token with the lower path index onto the token with the higher one: $\bar{\alpha}^{(L)}_{j,k_{L-1}}\bar{\alpha}^{(L-1)}_{k_{L-1},k_{L-2}}\dots\bar{\alpha}^{(1)}_{k_{1},i}$. The paper reads the bound as showing that the sensitivity is controlled by the depth, the number of heads and the context length, and expects stronger sinks to appear when the model becomes larger or is trained on longer context, to better control the sensitivity.

```quote
Let $C_{max}>0$ be the greatest Lipschitz constant of any layer of the Transformer, $H$ be the number of heads, and $\delta_{i}^{j}$ be $1$ iff $i=j$ and $0$ otherwise. [...] The bound tells us that the weighted paths across attention heads impact the sensitivity between tokens $i$ and $j$. From this perspective, the effect of attention sinks is clear: attention sinks help to control the impact a perturbation can have on the output. [...] Interestingly, the bound shows how the sensitivity is controlled by the depth, number of heads, and context length. [...] We therefore expect stronger sinks to appear when the model becomes larger or is trained on longer context, to better control the sensitivity.
```

> [!notation]
> - $\delta^j_i$ — the indicator that is $1$ when $i = j$ and $0$ otherwise; the diagonal term of the total attention.
> - $h$ — the number of heads in each layer; the source writes $H$ for it.
> - $C_{\mathrm{lip}}$ — the greatest Lipschitz constant of any layer; the source writes `C_max` for it.
> - $\mathcal{P}_{i \to j}$ — the set of causal paths from token $i$ to token $j$, each of length $L$.
> - $\bar{\alpha}^{(\ell)}_{i,j}$ — the total attention of layer $\ell$ from the query of token $i$ onto token $j$: the attention of every head added, plus the diagonal term $\delta^j_i / h$. The source writes `\alpha^{(\ell,h)}_{i,j}` for the attention of head $h$ of layer $\ell$ from the query of $i$ onto $j$, and its update rule sums over the keys $j \leq i$ that the query $i$ reads.
> - $\mathcal{J}^{(L)}_{ij}$ — the Jacobian of the layer-$L$ representation of token $j$ with respect to the layer-$0$ representation of token $i$: how a small perturbation of the one moves the other.

## Proof

The proof is in Appendix D of [[barbero2025why]]. The authors do not push the derivatives through the softmax, as the earlier over-squashing bound of [[barbero2024glasses]] also does not, to keep the result interpretable. The bound is built from the [[Causal attention mask]], which confines the paths to causal ones, from the [[Sub-multiplicative matrix norms]] of the layers' Jacobians, and from the assumption that the [[Queries and keys independent of the values|queries and keys are independent of the values]], which lets the attention weights be held fixed while the derivatives are taken.

## Remarks

- The bound is an upper bound on a sensitivity, not a measurement of it: [[barbero2025why]] write that their perturbation experiment "is a way to estimate" the Jacobian norm.
- The independence of queries and keys from the values is an assumption of the bound; the paper takes it for simplicity, to avoid pushing the partial derivatives through the softmax, which it says would make the result very messy (Appendix D).
- The bound does not say why the sink forms at the first token: it says a sink keeps the sensitivity small, and [[xiao2024efficient]]'s visibility argument says where a sink is most trained to form. The two answers together explain the location only up to the training dynamics.
- The prediction the paper reads from the bound — stronger sinks in larger models and in models trained on longer contexts — is measured in [[Attention sinks grow with training context length and model size]], on one family and one pre-training setup; the source does not vary the depth.
