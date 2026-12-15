---
type: assumption
summary: Each input is labelled by several independent labellers and kept in the dataset only if all labellers give the same label; otherwise it is discarded.
axis: target
source: "[[aitchison2021statistical]]"
locator: "Section 3, Equations (5) to (7)"
review: draft
---

Each input $x$ is shown to $r$ independent labellers, who each assign a label; the example is included in the dataset with the common label only if all $r$ agree, and is discarded otherwise. The source writes the number of labellers as $S$.

> [!notation]
> - $r$ — the number of independent labellers whose unanimous agreement keeps an example in the dataset.

```quote
To understand the statistical patterns that might emerge in these curated datasets, we consider a highly simplified generative model of consensus-formation.
In particular, we draw a random image $X$ from some underlying distribution over images, $\operatorname{P}\left(X\right)$, and ask $S$ humans to assign a label, $\{Y_{s}\}_{s=1}^{S}$ (e.g. using Mechanical Turk).
We force every labeller to label every image and if the image is ambiguous they are instructed to give a random label.
If all the labellers agree, $Y_{1}\mkern 2.0mu{=}\mkern 1.0muY_{2}\mkern 2.0mu{=}\mkern 1.0mu\dotsm\mkern 2.0mu{=}\mkern 1.0muY_{S}$, consensus is reached and we include the datapoint in the dataset.
If any of the labellers disagree consensus is not reached, and we exclude the datapoint (Fig. 1),
Formally, the observed random variable, $Y$, is taken to be the usual label if consensus was reached and None if consensus was not reached (Fig. 2B),

$\displaystyle Y|\{Y_{s}\}_{s=1}^{S}$
$\displaystyle=\begin{cases}Y_{1}&\text{if }Y_{1}\mkern 2.0mu{=}\mkern 1.0muY_{2}\mkern 2.0mu{=}\mkern 1.0mu\dotsm\mkern 2.0mu{=}\mkern 1.0muY_{S}\\
\texttt{None}&\text{otherwise}\end{cases}$

(5)

Taking the human labels, $Y_{s}$, to come from the set $\mathcal{Y}$, so $Y_{s}\in\mathcal{Y}$, the consensus label, $Y$, could be any of the underlying labels in $\mathcal{Y}$, or None if no consensus is reached, so $Y\in\mathcal{Y}\cup\left\{\texttt{None}\right\}$.
When consensus was reached, the likelihood is,

$\displaystyle\operatorname{P}\left(Y\mkern 2.0mu{=}\mkern 1.0muy|X,\theta\right)$
$\displaystyle=\operatorname{P}\left(\{Y_{s}\mkern 2.0mu{=}\mkern 1.0muy\}_{s=1}^{S}|X,\theta\right)=\prod_{s=1}^{S}\operatorname{P}\left(Y_{s}\mkern 2.0mu{=}\mkern 1.0muy|X,\theta\right)=\operatorname{P}\left(Y_{s}\mkern 2.0mu{=}\mkern 1.0muy|X,\theta\right)^{S}$

(6)

where we have assumed labellers are IID.
```

## Remarks

- The source's full generative model also keeps the probability that consensus fails, which carries information about the parameters even when the label is missing (Section 3).
- [[noci2021disentangling]] implement a synthetic version in which a trained neural network plays the role of the labellers.
