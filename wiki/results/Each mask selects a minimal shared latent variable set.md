---
type: result
summary: "For every mask in the hierarchical latent-variable model, there is a unique minimal set of latent variables carrying all information shared between the masked and visible observable blocks."
rigor: proved
kind: theorem
provenance: published
source: "[[kong2023understanding]]"
locator: "Theorem 1, Section 2.3"
assumes: ["[[Hierarchical latent variable data-generating process]]"]
independent-of: [target, architecture, initialization, objective, algorithm, regime]
shows: []
uses: []
review: draft
---

Under the [[Hierarchical latent variable data-generating process]], fix a mask $\mathcal{M}$ of observable blocks and its visible complement $\overline{\mathcal{M}}$. There exists a set $c$ of latent variable blocks and variables $s_{\mathcal{M}},s_{\overline{\mathcal{M}}}$ such that:

1. There are invertible functions $g_{\mathcal{M}}$ and $g_{\overline{\mathcal{M}}}$ with $v_{\mathcal{M}}=g_{\mathcal{M}}(c,s_{\mathcal{M}})$ and $v_{\overline{\mathcal{M}}}=g_{\overline{\mathcal{M}}}(c,s_{\overline{\mathcal{M}}})$, where $v_{\mathcal{M}}$ and $v_{\overline{\mathcal{M}}}$ are the masked and visible observable blocks.
2. $s_{\mathcal{M}}$ is independent of $(c,s_{\overline{\mathcal{M}}})$.
3. $c$ is minimal: no subset $c'$ of latent variable blocks with $\dim(c')<\dim(c)$ satisfies both conditions above.

The pair $(c,s_{\mathcal{M}})$ is unique for the mask; a suitable $s_{\overline{\mathcal{M}}}$ need not be unique.

```quote
(Locating the shared information $\mathbf{c}$): In a hierarchical latent variable structure $\mathbf{G}$, for each specific mask $\mathbf{m}$, there exists a corresponding minimal set of latent variables $\mathbf{c}$ such that the generating process of $\mathbf{x}$ can be expressed as in Figure 3 where the following conditions are satisfied:

- 1.

$\mathbf{x}_{\mathbf{m}}=g_{\mathbf{x}_{\mathbf{m}}}(\mathbf{c},\mathbf{s}_{\mathbf{m}})$ and $\mathbf{x}_{\mathbf{m}^{c}}=g_{\mathbf{x}_{\mathbf{m}^{c}}}(\mathbf{c},\mathbf{s}_{\mathbf{m}^{c}})$ where both $g_{\mathbf{x}_{\mathbf{m}}}$ and $g_{\mathbf{x}_{\mathbf{m}^{c}}}$ are invertible;

- 2.

$\mathbf{s}_{\mathbf{m}}\perp\!\!\!\!\perp(\mathbf{c},\mathbf{s}_{\mathbf{m}^{c}})$;

- 3.

$\mathbf{c}$ is minimal: $\forall\mathbf{c}^{\prime}\subset\mathbf{Z}$ such that $\text{dim}(\mathbf{c}^{\prime})<\text{dim}(\mathbf{c})$, $\mathbf{c}^{\prime}$ cannot satisfy the two conditions above.

Such $\mathbf{c}$ and the corresponding $\mathbf{s}_{\mathbf{m}}$ are unique and can be located from the hierarchical structure by executing Algorithm 1. Furthermore, $\mathbf{s}_{\mathbf{m}^{c}}$ can be found through Algorithm 2.
```

> [!notation]
> - $\mathcal{M}$ — the set of masked observable blocks; $\overline{\mathcal{M}}$ is its complement, the visible blocks.
> - $v_{\mathcal{M}},v_{\overline{\mathcal{M}}}$ — the collections of masked and visible observable blocks.
> - $c$ — the minimal set of latent variable blocks shared by the masked and visible parts.
> - $s_{\mathcal{M}},s_{\overline{\mathcal{M}}}$ — the information specific to the masked part and to the visible part respectively.
> - $g_{\mathcal{M}},g_{\overline{\mathcal{M}}}$ — invertible functions generating the masked and visible observable blocks from the shared and part-specific information.

## Proof

Proved in Appendix A of [[kong2023understanding]]: Algorithm 1 computes, for a given mask, the minimal set of latent variables that are common ancestors of the masked and visible branches, and the proof establishes existence, invertibility, independence, minimality and uniqueness directly; Algorithm 2 then constructs one suitable visible-part variable $s_{\overline{\mathcal{M}}}$.

## Remarks

- The theorem holds for every fixed mask and every hierarchical latent-variable graph; it locates the shared information but does not by itself say how the level of the shared variables changes with the masking ratio or patch size.
- The minimal set $c$ and its hidden-part variable $s_{\mathcal{M}}$ are unique, while the visible-part variable $s_{\overline{\mathcal{M}}}$ need not be.
