---
type: result
summary: Under a realizable equilibrium, a suitable loss, regular reparameterization manifolds and a zero-centered gradient penalty, simultaneous gradient descent converges locally to the product of the equilibrium manifolds.
rigor: proved
kind: theorem
provenance: published
source: "[[mescheder2018which]]"
locator: "Theorem 4.1, proved in Appendix D"
assumes: ["[[A realizable equilibrium has a zero discriminator near the data support]]", "[[The discriminator loss has nonzero slope and negative curvature at zero]]", "[[The reparameterization manifolds are regular at the equilibrium]]", "[[Zero-centered gradient penalty]]", "[[Simultaneous gradient descent]]", "[[Small constant learning rate]]", "[[The initial parameters lie near the equilibrium of a regularized GAN]]", "[[Infinite training time]]"]
independent-of: [target]
about: ["[[Cycles in the space of distributions]]", "[[Generative adversarial networks]]", "[[Min-max optimization]]"]
architectures: ["[[Generative adversarial networks]]"]
review: draft
---

Consider a [[Generative adversarial network (definition)|generative adversarial network]] trained with a [[Zero-centered gradient penalty]], either $R_1$ or $R_2$, and the [[Simultaneous gradient descent]] updates of the penalized objective. Suppose [[A realizable equilibrium has a zero discriminator near the data support]] holds at $(v^\star,u^\star)$, that the loss satisfies [[The discriminator loss has nonzero slope and negative curvature at zero]], and that [[The reparameterization manifolds are regular at the equilibrium]]. Then, for a [[Small constant learning rate|small enough constant learning rate $\eta$]], the iterates converge to the product

$$\mathcal{M}\times\mathcal{K}$$

of the generator manifold $\mathcal{M}=\{v\mid\mathcal{G}_v=\mathcal{D}\}$ and the discriminator manifold $\mathcal{K}$, in a neighborhood of $(v^\star,u^\star)$, with at least linear rate of convergence. In particular, the generated distribution converges to the data distribution even though the generator parameters need not converge to one point. The source states the same conclusion for alternating gradient descent.

```quote
#### Theorem 4.1 .

Assume Assumption I, II and III hold
for $(\theta^{*},\psi^{*})$.
For small enough learning rates, simultaneous and
alternating gradient descent for $\tilde{v}_{1}$ and $\tilde{v}_{2}$
are both convergent to $\mathcal{M}_{G}\times\mathcal{M}_{D}$
in a neighborhood of $(\theta^{*},\psi^{*})$.
Moreover, the rate of convergence is at least linear.
```

> [!notation]
> - $v^\star$ — the equilibrium generator parameters; the source writes them `\theta^{*}`.
> - $u^\star$ — the equilibrium discriminator parameters; the source writes them `\psi^{*}`.
> - $v$ — a generator parameter vector; the source writes it `\theta`.
> - $u$ — a discriminator parameter vector; the source writes it `\psi`.
> - $\mathcal{M}$ — the generator reparameterization manifold: all parameter vectors producing the data distribution $\mathcal{D}$; the source writes it `\mathcal{M}_{G}`.
> - $\mathcal{K}$ — the discriminator reparameterization manifold: all parameter vectors where the discriminator and its input gradient vanish on the data support; the source writes it `\mathcal{M}_{D}`.
> - $R_1$, $R_2$ — the two zero-centered gradient penalties, averaged over the data and generator distributions.
> - $\mathcal{G}_v$ — the distribution of samples from the generator with parameters $v$.
> - $\tilde V_1$, $\tilde V_2$ — the penalized gradient vector fields for $R_1$ and $R_2$; the source writes them `\tilde{v}_{1}` and `\tilde{v}_{2}`.

## Proof

The source proves Theorem 4.1 in Appendix D. For the regularized gradient vector field for $R_1$ (the field for $R_2$ is the same with its generator-averaged gradient)

$$\tilde V_1(v,u)=\begin{pmatrix}-\nabla_v \mathcal{L}(v,u)\\ \nabla_u \mathcal{L}(v,u)-\nabla_u R_1(v,u)\end{pmatrix},$$

the proof computes its Jacobian at $(v^\star,u^\star)$, shows that on the subspace transverse to the tangent space of $\mathcal{M}\times\mathcal{K}$ the discriminator block is negative definite and the mixed block has full column rank (Lemmas D.5 and D.6), and then applies the discrete convergence theorem for equilibria that are submanifolds (Theorem A.3 and Lemma A.4). The same argument is carried out for alternating updates.

## Remarks

- The convergence is to a manifold rather than to a single parameter vector: every point of $\mathcal{M}$ gives the same generated distribution $\mathcal{D}$, so this is a statement about convergence in the space of distributions even when the parameterization is redundant.
- The theorem covers the case where the data and generator distributions lie on lower-dimensional manifolds and do not share support near equilibrium, which was the situation excluded by the absolute-continuity and shared-support assumptions of earlier local stability results.
- The source states the result for $\chi(t)=t$ (the Wasserstein GAN loss) as Remark D.7 with a modified discriminator manifold condition, and for a broader class of weighted gradient penalties as Remark D.8.
- The source writes the equilibrium parameters as `\theta^{*}` and `\psi^{*}` and the penalized fields as `\tilde{v}_{1}` and `\tilde{v}_{2}`; this note writes the parameters $v^\star,u^\star$ and the fields $\tilde V_1,\tilde V_2$, as in [[Simultaneous gradient descent]].
