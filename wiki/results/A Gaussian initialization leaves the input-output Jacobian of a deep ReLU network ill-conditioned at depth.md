---
type: result
summary: At critical initialization with Gaussian weights, the largest singular value of the input-output Jacobian of a deep ReLU network grows linearly with the depth, so no Gaussian initialization makes the Jacobian well-conditioned at depth.
rigor: proved
kind: theorem
provenance: published
source: "[[pennington2017resurrecting]]"
locator: "Section 2.5.1, Eq. (17) and the sentences after it"
assumes: ["[[Critical initialization with unit mean squared Jacobian factor]]"]
independent-of: [data, target, objective, algorithm, regime]
uses: ["[[Input-output Jacobian]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Vanishing and exploding gradients]]"]
review: draft
---

Let a fully connected network with the ReLU activation have $L$ layers of width $m$, and let every weight matrix have i.i.d. Gaussian entries of variance $\sigma_w^2/m$ and every bias an i.i.d. Gaussian of variance $\sigma_b^2$. Let the pre-activations be at their fixed-point distribution of variance $q^\star$, which the signal-propagation recursion reaches in a few layers, and write $\pi_{\mathrm{lin}}$ for the probability that a unit of the activation is in its linear regime. Then the largest singular value of the [[Input-output Jacobian|input-output Jacobian]] satisfies, for large $L$,

$$s_{\max}^2 = (\sigma_w^2 \pi_{\mathrm{lin}})^L \left(\frac{\mathrm{e}}{\pi_{\mathrm{lin}}} L + O(1)\right),$$

where $\pi_{\mathrm{lin}} = 1/2$ for the ReLU activation, independent of $q^\star$. Recall that $\chi = \sigma_w^2 \pi_{\mathrm{lin}}$: if $\chi > 1$, $s_{\max}^2$ grows exponentially with the depth, if $\chi < 1$ it decays exponentially, and even at criticality, when $\chi = 1$, it still grows linearly with the depth; the variance of the eigenvalue distribution of $JJ^\top$ is $L/\pi_{\mathrm{lin}}$ at criticality and likewise grows linearly with the depth. For this ReLU network, no choice of Gaussian initialization prevents this linear growth at criticality, so none keeps the Jacobian well-conditioned as the depth grows.

```quote
Recalling that $\chi=\sigma_{w}^{2}p(q^{*})$, we find exponential growth in $\lambda_{\text{max}}$ if $\chi>1$ and exponential decay if $\chi<1$. Moreover, even at criticality when $\chi=1$, $\lambda_{\max}$ still grows linearly with depth. [...] Both moments generically either exponentially grow or vanish. However even at criticality, when $\chi=\sigma_{w}^{2}p(q^{*})=1$, the variance $\sigma_{JJ^{T}}^{2}=m_{2}-m_{1}^{2}=\frac{L}{p(q^{*})}$ still exhibits linear growth with depth. [...] Thus for both ReLU and hard-tanh networks, no choice of Gaussian initialization can ever prevent this linear growth, both in $\sigma_{JJ^{T}}^{2}$ and $\lambda_{\text{max}}$, implying that even critical Gaussian initializations will always lead to a failure of dynamical isometry at large depth for these networks.
```

> [!notation]
> - $s_{\max}$ — the largest singular value of the [[Input-output Jacobian|input-output Jacobian]] $J$.
> - $\pi_{\mathrm{lin}}$ — the probability that a unit of the activation is in its linear regime; for the ReLU activation $\pi_{\mathrm{lin}} = 1/2$, independent of the variance $q^\star$ of the pre-activations. The source writes it `p`; the wiki uses `p` for the number of parameters, so this note writes it with a subscript.
> - $\chi$ — the mean of the squared singular values of one layer's Jacobian factor in a random deep network at large width; the mean squared singular value of the whole input-output Jacobian is $\chi^L$.
> - $q^\star$ — the variance of the Gaussian limit of the pre-activations at the fixed point of the signal-propagation recursion.

## Proof

In the source, Section 2.5.1. The S-transform of the product of the Gaussian weight matrices and the diagonal matrices of activation derivatives is computed in closed form (their Eqs. (15) and (16)), and the spectral edges and the moments of the eigenvalue distribution of $JJ^\top$ follow from it (their Eqs. (17) and (19)); the statement above keeps the two extreme consequences of Eq. (17) and the variance of Eq. (19).

## Remarks

- The source writes the network with square weight matrices whose entries have variance $\sigma_w^2$ divided by the width, with the width written `N` in the source; this note writes the variance per entry as $\sigma_w^2/m$ with $m$ the width, as the wiki does for a fully connected network, and keeps the source's $\sigma_w$, $\sigma_b$ and $q^\star$, which the wiki has no symbols for. The source's `e` for the base of the natural logarithm is written $\mathrm{e}$ here.
- The statement is about the conditioning of the Jacobian at initialization, not about training speed; the source measures the training speed separately (Section 3). The mean squared singular value is one at criticality, so the gradients neither vanish nor explode on average; the failure is in the spread of the singular values, a few directions that stretch linearly in the depth while the mean stays one.
- The fixed-point assumption on the pre-activations is the source's own approximation: it says that when the recursion approaches the fixed point in a few layers, taking $q^\star$ at all depths is a good approximation for large $L$ (Section 2.2). The computation is in the large-width limit.
- The same linear growth at criticality holds for the hard-tanh activation with Gaussian weights, with $\pi_{\mathrm{lin}}$ the fraction of units in the linear regime, which depends on $q^\star$ (Section 2.5 of the source). The statement above keeps the ReLU case, where $\pi_{\mathrm{lin}} = 1/2$ is fixed.
