---
type: result
summary: In a toy model of superposition, both parameter-decomposition methods learn parameter components that correspond one-to-one with the columns of the embedding matrix, the rank-one ground-truth mechanisms.
rigor: empirical
provenance: published
source: "[[braun2025apd]]"
locator: "Section 3.1"
assumes: ["[[Sparse one-hot feature inputs]]", "[[Input reconstruction target]]", "[[Mechanistic description length objective]]", "[[Attribution-based Parameter Decomposition (definition)]]"]
uses: ["[[Toy model of superposition (definition)]]"]
models: ["[[Toy model of superposition]]"]
unreported: [initialization, regime]
about: ["[[Parameter decomposition]]"]
review: draft
---

In the [[Toy model of superposition (definition)|toy model of superposition]], the inputs are [[sparse one-hot feature inputs|sparse one-hot features]] on $[0,1]$ and the model is $\hat x = \varphi(W^\top W x + b)$ with $W \in \mathbb{R}^{m_1 \times m_2}$ and $m_1 < m_2$. Its ground-truth mechanisms are the $m_2$ rank-one matrices that are zero everywhere except in one column, where they carry that column of $W$, so that they sum to $W$; a column of $W$ is only ‘used’ when its feature is active, up to interference terms from inactive features that the source expects to be small. Both methods of parameter decomposition find components that match them: [[braun2025apd]] report that Attribution-based Parameter Decomposition (APD) learns components that closely correspond to these matrices in the $5$-feature $2$-dimension and the $40$-feature $10$-dimension settings, with a mean max cosine similarity of about $1$ but a mean L2 ratio of about $0.9$, a shrinkage of the components; [[bushnaq2025spd]] report that Stochastic Parameter Decomposition (SPD) recovers the same mechanisms with both quantities about $1$, a closer match than APD and with less hyperparameter tuning.

```quote
We find that APD can successfully learn parameter components $\{P_{c}\}$ that closely correspond to the matrices $\{Z^{(c)}\}$ (Figure 3). We observe that the sum of the components is equal to $W$ in the target network. [...] The MMCS and ML2R for both $\text{TMS}_{5-2}$ and $\text{TMS}_{40-10}$ are shown in Table 1. We see in both settings that the MMCS values are $\approx 1$. [...] However, the ML2R is close to $0.9$, implying there is some amount of ‘shrinkage’, reminiscent of feature shrinkage in SAEs (Jermyn et al., 2024; Wright and Sharkey, 2024).
```

## Method

Both papers train the decomposition on the same model the [[Toy model of superposition (definition)|toy model]] is built from, with the inputs drawn from the [[sparse one-hot feature inputs|sparse one-hot]] distribution, and measure the match between each column of the target's embedding matrix and the component that aligns with it best: the mean max cosine similarity, the average over columns of the largest cosine similarity with any component, and the mean L2 ratio, the average of the ratio of the norms of the matched column and component. APD is trained with gradient attributions, a top-$k$ sparse forward pass and a Schatten-$p$ penalty; SPD with rank-one subcomponents, learned causal importance functions and stochastic masks. The two-layer variant of the model with an identity matrix between the layers is studied in [[bushnaq2025spd]] only, where APD fails to learn the ground truth and SPD finds $m_2 + m_1$ subcomponents of non-negligible norm.

## Remarks

- The result is an empirical observation on toy models with a known ground truth, not a theorem: nothing says the method finds the mechanisms of a network whose mechanisms are not known.
- The shrinkage APD shows is reminiscent of feature shrinkage in sparse autoencoders; [[braun2025apd]] speculate that it is caused by a forced trade-off between the top-$k$ reconstruction loss and the Schatten-$p$ penalty, and [[bushnaq2025spd]] report that SPD, which does not optimize for simplicity, avoids it.
- The sources do not decompose the biases; each treats them as a component that is active for every input and leaves their decomposition to future work.
- The source writes the mechanisms `Z^{(c)}` and the components `P_{c}`; the wiki's notation is given in [[Parameter component]].