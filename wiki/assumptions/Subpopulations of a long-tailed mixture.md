---
type: assumption
summary: The unlabeled data is a mixture of disjointly supported component distributions whose mixture coefficients are drawn from a frequency prior, and the training multiplicities of the subpopulations follow from the draw.
axis: data
models: []
about: ["[[Memorization and the long tail]]"]
review: draft
---

The unlabeled data distribution is a mixture of $N$ fixed component distributions $M_1, \dots, M_N$ that have disjoint support: the component $M_j$ is supported over a set $U_j$, and $U_j \cap U_k = \emptyset$ for $j \ne k$. The mixture coefficients are drawn from a frequency prior before the data are drawn; the paper's motivation is that in image and text datasets the relative frequency of the subpopulations has been observed to be long tailed. The set $U_j$ is the **subpopulation** that the component represents.

The training data are drawn i.i.d. from the mixture. For a subpopulation $U_j$ the algorithm sees $\mathfrak{m}_j$ examples, the **multiplicity** of $U_j$; the mass $\mathfrak{q}_j$ of $U_j$ in the mixture is drawn from the frequency prior and is unknown before the draw. The labeling function is drawn from a prior over functions from the subpopulations to the labels, the entire subpopulation $U_j$ carries the label of its index under that function, and the observed labels may be noisy.

> [!notation]
> - $M_j$ — the distribution of the unlabeled points in the subpopulation $U_j$, one of the $N$ mixture components.
> - $N$ — the number of subpopulations of the mixture, a large number; the source writes it `$N$` with the subpopulations indexed by `$i\in[N]$`.
> - $U_j$ — the support of $M_j$, the subpopulation it represents; the supports are disjoint across components. The source writes it `$X_j$`.
> - $\mathfrak{q}_j$ — the mass of the mixture on $U_j$, the frequency of the subpopulation $U_j$ in the unlabeled distribution.
> - $\mathfrak{m}_j$ — the multiplicity of $U_j$ in the training data, the number of drawn points that fall in $U_j$.

## Remarks

- The source's construction draws the mixture coefficients by sampling the distribution over the subpopulation indices from the prior; the count of the points of a subpopulation in a sample of $n$ i.i.d. draws is then a binomial draw with success probability equal to the mass $\mathfrak{q}_j$ — the writer's reading of the draw, which the source does not state.
- The labeling prior is an arbitrary distribution over functions from the subpopulation indices to the labels, so the label of a subpopulation is its index's value under a drawn function; the source notes such a prior can reflect a situation where a subpopulation "close" to two others is likely to have the same label as either.
- The source extends the construction to sampling from a general distribution over frequencies instead of the uniform distribution over a list (Section 2.2).

## References

Source: [[feldman2020does]], Sec. 4.

- [[Long-tailed mixture model]]
- [[Point frequencies drawn independently from a prior]]
- [[Labeling function drawn from a prior]]
