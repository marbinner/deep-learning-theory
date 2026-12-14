---
type: result
summary: With dropout on the activations, complete correlation is not a fixed point of the correlation map for any positive weight variance and any rate below one, so the critical point and the diverging depth scale disappear.
rigor: heuristic
provenance: published
source: "[[schoenholz2017deep]]"
locator: "Section 3.1, Eqs. (12) and (13)"
assumes: ["[[Gaussian initialization of a fully connected network]]", "[[Wide hidden layers]]", "[[Bounded activation]]", "[[Dropout on the activations]]", "[[Asymptotic depth]]"]
independent-of: [data, target, objective, algorithm]
architectures: ["[[Multilayer perceptron]]"]
excludes: ["[[Order-to-chaos transition]]"]
about: ["[[Edge of chaos]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

Apply [[Dropout on the activations|dropout]] to a network with [[Gaussian initialization of a fully connected network|Gaussian weights and biases]], in the [[wide hidden layers|limit of large width]], with a [[bounded activation]], and take the squared length of each input to have reached the fixed point $\bar q^\star$ of the length map with dropout, as the source does by way of the short range of the length scale. If two inputs are completely correlated in one layer, their correlation in the next layer is then strictly less than one, for every positive weight variance and every dropout rate $\rho < 1$: the masks of the two inputs are drawn independently, so with a positive weight variance complete correlation cannot be preserved.

Complete correlation is therefore not a fixed point of the correlation map. There is no ordered phase in which two inputs stay asymptotically correlated and no sharp critical point; the source does not expect the [[correlation depth scale]] to diverge, and its Figure 3(c) shows none for the rates it measures.

```quote
To see that $\bar{c}^{*}=1$ is no longer a fixed point of these dynamics consider what happens to eq. 12 when we input $\bar{c}^{l}=1$. For simplicity, we leverage the short range of $\xi_{q}$ to replace $\bar{q}_{aa}^{l}=\bar{q}_{bb}^{l}=\bar{q}^{*}$. We find (see Appendix 7.5), [...] The second term is positive for any $\rho<1$. This implies that if $\bar{c}^{l}_{ab}=1$ for any $l$ then $\bar{c}^{l+1}_{ab}<1$. Thus, $c^{*}=1$ is not a fixed point of eq. 12 for any $\rho<1$. [...] Importantly, since there is no longer a sharp critical point with dropout we do not expect a diverging depth scale.
```

## Derivation

The source extends the mean-field recursion to dropout in Appendix 7.4. The variance of one input propagates as without dropout with the weight variance rescaled by $1/\rho$, while the covariance of two inputs has the same form as before (Section 3.1, Eqs. (11) and (12)). Substituting complete correlation into the covariance recursion, and using the short range of the variance scale to set both variances to the fixed variance, gives a next-layer correlation below one by a term proportional to $(1-\rho)/\rho$, which is positive for every positive weight variance and every rate below one (Appendix 7.5). The source tests the prediction by iterating the map with dropout and plotting the asymptotic correlation and the depth scale for rates from 0.8 to 1.0 (Figure 3).

## Remarks

- The source's symbol for the correlation with dropout is `\bar{c}^{l}_{ab}` and for the fixed variance `\bar{q}^{*}`; this note keeps the symbol $\rho$ for the dropout rate.
- The inequality is derived under the approximation that the squared lengths of the two inputs are both at the fixed variance, which the source makes "for simplicity" by way of the short range of the length scale (Appendix 7.5, "subject to the approximation"). It is not exact at a finite depth, though the length scale is short.
- This is the reason the source gives for preferring a framework that predicts a finite depth scale everywhere over one that assumes criticality: with dropout there is no critical point to be near (Section 1 and Section 3.1).
- The statement is about dropout in the forward propagation. The source does not analyse dropout applied only during training, and the condition here is on the function the network computes.
