---
type: result
summary: "For fine-grained mixtures of experts, the loss is fitted by a constant plus a power law in the total parameters, whose constant falls with granularity, plus a power law in the training tokens that does not depend on granularity."
rigor: empirical
provenance: published
source: "[[krajewski2024scaling]]"
locator: "Section 5.3, Eq. (9) and Section 5.4, Table 1"
assumes: ["[[Mixture of experts layer]]", "[[C4]]", "[[Next-token prediction on text]]", "[[Cross-entropy of the next token]]", "[[AdamW]]", "[[A truncated normal initialization with reduced scale]]", "[[The dataset is effectively infinite]]", "[[Expert choice routing]]"]
architectures: ["[[Transformers]]"]
uses: ["[[Granularity of a mixture of experts]]"]
about: ["[[Neural scaling laws]]", "[[Scaling laws for mixture of experts]]"]
review: draft
---

For decoder-only Transformer language models whose feed-forward layers are replaced by a [[Mixture of experts layer|mixture of experts]] of [[Granularity of a mixture of experts|granularity]] $G$, the smoothed loss on the training tokens is fitted by

$$\hat R(p, D, G) = R_\infty + \frac{\zeta\,G^{-\gamma} + P}{p^{\alpha}} + \frac{Q}{D^{\beta}},$$

where $p$ is the number of non-embedding parameters, $D$ the number of training tokens, $R_\infty$ the irreducible loss, and $P$, $Q$, $\zeta$, $\alpha$, $\beta$ and $\gamma$ are constants. The loss falls as a power law in the parameters with exponent $\alpha$ and in the tokens with exponent $\beta$, and the granularity enters only the parameter term: a larger granularity lowers the loss, with returns that fall as a power of $G$ and a gain that is bounded, because the term tends to $P$ as $G$ grows. The token term is the same at every granularity.

Fitted to a grid of runs, the coefficients of the mixture of experts are $P = 18.1$, $\alpha = 0.115$, $Q = 30.8$, $\beta = 0.147$, $\zeta = 2.1$, $\gamma = 0.58$ and $R_\infty = 0.47$, with a root-mean-square error of $0.015$; the same form without the granularity term fits the dense models with $P = 16.3$, $\alpha = 0.126$, $Q = 26.7$, $\beta = 0.127$ and $R_\infty = 0.47$. The exponent in the parameters is therefore smaller for the mixture of experts and the exponent in the tokens larger, which the source reads as a slower start for the sparse model and a better rate once it is trained.

> [!notation]
> - $D$ — the number of training tokens.
> - $R_\infty$ — the irreducible loss: the value that the loss approaches as the parameters and the tokens grow without bound.
> - $\alpha$ — the exponent of the number of parameters.
> - $P$ — the constant of the parameter term: what the granularity can lower the parameter term towards. The source writes it `a`.
> - $Q$ — the constant of the token term. The source writes it `b`.
> - $\zeta$ — the coefficient of the granularity term.
> - $\gamma$ — the exponent of the granularity.
> - $\beta$ — the exponent of the number of training tokens.

```quote
Granularity and Model Size $N$.
We consider $\alpha$ to be a constant that describes how the function scales with $N$. In this work, we assume polynomial functional forms that rule out the potential dependency of $\alpha$ on $G$ given the form of Eq. 4.
Therefore, the only element dependent on $G$ is $a_{G}$:

$\displaystyle\mathcal{L}(N,D,G)=c+\left(\frac{g}{G^{\gamma}}+a\right)\frac{1}{N^{\alpha}}+\frac{b}{D^{\beta}}.$

(9)

Finally, one could consider omitting the constant $a$ in the equation above, and it would still reduce to 4 for constant $N$ and $D$.
```

## Method

The runs are decoder-only Transformers on [[C4]] with [[Expert choice routing]], trained with [[AdamW]] at a weight decay of $0.1$, a maximum learning rate of $2\times10^{-4}$ warmed up over the first per cent of steps and decayed by a cosine schedule to $2\times10^{-5}$, a batch of half a million tokens in sequences of 2048, and the truncated normal initialization of [[A truncated normal initialization with reduced scale]] (Appendix A). The feed-forward layer of every block is replaced by a routed layer of expansion rate 64, and the granularity takes the values 1, 2, 4, 8 and 16. The runs number more than a hundred, with 129 million to 3.7 billion non-embedding parameters and 16, 33, 66 or 130 billion tokens. The loss is the smoothed training loss, which the source uses in place of a held-out loss; every run sees fewer tokens than the corpus holds; the fit minimizes a Huber loss by BFGS, and the source reports a validation error of $0.019$ after refitting without the best-performing fifth of the models.

## Remarks

- The source writes the irreducible loss as `c`, the parameter-term constant as `a`, the token-term constant as `b` and the granularity exponent as `\gamma`; they are written $R_\infty$, $P$, $Q$ and $\gamma$ here, because `c` is the constant of a power law in this wiki, `a` and `b` are the coefficients of the bilinear law of [[The loss of a routed language model is bilinear in the logarithm of its size and of its expert count]], and `b` is the bias of a layer.
- The source keeps the exponent $\alpha$ and the constants $P$ and $Q$ independent of the granularity, and gives two arguments: that the irreducible loss cannot depend on the architecture, and that the difference between training on 16 and 65 billion tokens is nearly the same at every granularity, so that there is no interaction between the tokens and the granularity (Section 5.3).
- The law is a fit to the training loss of models that are still improving; the source says that its models have not converged and that its analysis is of the smoothed training loss, which it uses after the dense scaling-law study it cites, in a setting it assumes to be the infinite-data regime.
- The source reports that a granularity of 64 in a model of width 256, with a router larger than the active experts, gives a worse loss, which its law does not describe (Section 7).
- The source fixes the expansion rate at 64 in its main text and reports that the same findings hold at 16 in its Appendix D; the number of experts is the granularity times the expansion rate, so the active parameters are unchanged as the granularity changes, while the number of experts that a token reaches grows with it.
