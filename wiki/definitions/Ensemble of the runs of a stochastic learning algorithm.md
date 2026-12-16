---
type: definition
kind: procedure
aliases: [Ensemble of the runs of a stochastic learning algorithm]
summary: The ensemble of a stochastic learning algorithm gives each label, at each input, the probability that one run of the algorithm predicts that label.
source: "[[jiang2022assessing]]"
locator: "Section 3, Eq. (2)"
uses: ["[[Ensemble predictor]]"]
review: draft
---

Let $\mathcal{A}$ be a stochastic learning algorithm that induces a distribution $\mathscr{H}_{\mathcal{A}}$ over hypotheses $h \colon \mathcal{X} \to \mathcal{Y}$, where $\mathcal{Y}$ is the label space with $K$ labels. The **ensemble** of the algorithm, written $\tilde h$, is the predictor that at an input $x$ gives the label $y$ the probability that one run of the algorithm predicts $y$ at $x$,

$$\tilde h_y(x) = \mathbb{E}_{\mathscr{H}_{\mathcal{A}}}\bigl[\mathbf{1}[h(x) = y]\bigr] ,$$

averaged over the runs $h \sim \mathscr{H}_{\mathcal{A}}$. The output of $\tilde h$ is a vector of probabilities over the labels, not the one-hot prediction of a plurality vote.

> [!notation]
> - $\mathcal{A}$ — a stochastic learning algorithm: any rule that turns data into a hypothesis at random.
> - $\mathscr{H}_{\mathcal{A}}$ — the distribution over hypotheses that the algorithm $\mathcal{A}$ induces; $h \sim \mathscr{H}_{\mathcal{A}}$ is one run of the algorithm.
> - $h$ — one hypothesis: a map from an input to a label, the output of one run of a learning algorithm.
> - $\tilde h$ — the ensemble of the algorithm $\mathcal{A}$: the predictor whose value at $y$ and $x$ is the probability that one run of $\mathcal{A}$ predicts $y$ at $x$.

```quote
Let $\tilde{h}$ denote the “ensemble” corresponding to $h\sim\mathscr{H}_{\mathcal{A}}$. In particular, define

$\displaystyle\tilde{h}_{k}(x)\triangleq\mathbb{E}_{\mathscr{H}_{\mathcal{A}}}\left[\mathbbm{1}[h(x)=k]\right]$

(2)

to be the probability value (between $[0,1]$) given by the ensemble $\tilde{h}$ for the $k^{th}$ class. Note that the output of $\tilde{h}$ is not a one-hot value based on plurality vote.
```

## Remarks

- The ensemble is defined by the distribution over hypotheses, not by a set of trained models: a deep ensemble of $M$ independently trained networks estimates it by averaging the one-hot predictions of its $M$ members, and [[jiang2022assessing]] measures its calibration with $M = 100$ members (Table 1). The [[Ensemble predictor]] is the general notion of averaging member predictions; here the members are the runs of one algorithm and the average is of one-hot predictions.
- The stochasticity that defines $\mathscr{H}_{\mathcal{A}}$ is left open by the source: it may come from the random initialization, from the order in which a fixed training set is seen, or from the training data itself, which may be drawn at random or be two disjoint halves of one sample ([[jiang2022assessing]], Section 3).
- The ensemble of the algorithm is what the theorems of [[jiang2022assessing]] require to be calibrated; a two-member ensemble made of the two runs of one pair is a different, much smaller object, and the source reports that it is poorly calibrated even where GDE holds (its Table 1 and Section 5); the source takes this to suggest that the variance of the disagreement and of the test error over the runs is unusually small, and reports the variance of the test error as small in its Tables 1 and 3 (its Section 4 and Appendix B.2).