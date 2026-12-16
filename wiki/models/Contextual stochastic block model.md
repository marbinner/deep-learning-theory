---
type: model
summary: "A graph with communities and node features that both carry the label, the model in which graph convolutions are analysed."
home: "[[Model systems]]"
prerequisites: ["[[Spiked covariance model]]"]
frameworks: ["[[High-dimensional asymptotics]]"]
explains: []
review: draft
---

> [!claim]
> The contextual stochastic block model puts two sources of the same latent partition in one dataset: a sparse graph whose edge probability depends on the planted partition, and node covariates that are Gaussian around one shared direction. Its threshold is the sum of the two signals, $\psi^2 + \zeta^2/\gamma = 1$: below it no estimator recovers the partition and no test detects it, above it an estimator does, and the threshold is proved sharp for every average degree above one.

The **contextual stochastic block model** is a graph together with node features, where both carry the label of every node. It was introduced by [[deshpande2018contextual]], which takes the simple case of two latent clusters of approximately equal size, where the covariates complement the graph: each source on its own has a known threshold, the stochastic block model's $\psi \ge 1$ for detection and the spiked covariance model's $\zeta > \sqrt{\gamma}$, and in the combination the two signals add. The page states the model, its threshold from three directions — a cavity prediction, a proof for large average degree, and a proof for every average degree above one — and the two observation models on which the result rests. The model is the setting in which [[Graph neural networks|graph convolutions]] are analysed, but the results on this page are information-theoretic: they say when recovery of the planted partition is possible, not what a network trained on the model achieves.

## Definition

![[Contextual stochastic block model (definition)]]

The inputs are the pair $(A^G, C)$: the adjacency matrix of a sparse two-cluster graph, and the matrix of the node covariates. The three numbers $\nu$, $\psi$, $\zeta$ — the average degree, the normalized degree separation and the covariate signal strength — fix the model; the source assumes them fixed and known, and the results on this page assume them so ([[A two-cluster contextual block model with known strengths]]). Two nodes in the same cluster are slightly more likely to be connected and have slightly positively correlated covariates; two nodes in different clusters are the other way round. The limit is the proportional limit $p, n \to \infty$ with $p/n \to 1/\gamma$, so that $\gamma$ is the limit of $n/p$, the ratio of the graph's vertices to the covariate dimension, as [[deshpande2018contextual]] states it ($p/n \to 1/\gamma$) and as [[lu2020contextual]] states it ($n/p \to \gamma$).

Three conditions on the setup recur below, and each result names the ones it needs. The proportional limit $p/n \to 1/\gamma$ is a limit on the sizes of the model, the same limit as [[Proportional asymptotics|proportional asymptotics]] under the reciprocal letter. The [[A large average degree|large average degree]] $\nu \to \infty$ is the regime in which the [[The Gaussian observation model|Gaussian observation model]] — the graph entries Gaussian instead of Bernoulli — describes the graph. And the [[An average degree above one|average degree above one]] $\nu > 1$, so that the graph has a giant component, is the regime in which the sharp threshold is proved for every fixed degree. The last is the weaker condition: a large degree is above one, so [[A large average degree]] implies [[An average degree above one]], and the middle one is the regime of the first rigorous confirmation of the threshold.

## Why theory uses it

- **The two sources combine additively, and the threshold is a number.** Each source alone has a threshold of its own, and in the combination the two enter the threshold as a sum: $\psi^2 + \zeta^2/\gamma > 1$. The formula is proved, not only predicted: it is the cavity prediction of [[deshpande2018contextual]] (Claim 3), confirmed up to a vanishing term at large degree (Theorem 4 of the source) and proved sharp for every $\nu > 1$ by [[lu2020contextual]] (Theorems 1 and 2).
- **It interpolates between two models whose thresholds were known.** With $\zeta = 0$ the model is the stochastic block model, whose sparse threshold is $\psi \ge 1$ for detection and $\psi > 1$ for weak recovery at fixed $\nu > 1$, established by a series of papers; with $\psi = 0$ it is the spiked covariance model of [[Spiked covariance model]], whose weak recovery threshold $\zeta > \sqrt{\gamma}$ follows from the [[Spiked covariance model|BBP phase transition]]. The contextual model is what the two become when the two signals are present together, and the threshold of the combination is the sum of the two signals ([[deshpande2018contextual]], Claim 3 and its two corner cases).
- **Both sides of the threshold are proved.** Below the threshold the planted model is contiguous to the null model with no signal, so no test distinguishes them and weak recovery is impossible; above it the two sequences of measures are mutually asymptotically singular and an estimator of the partition exists ([[lu2020contextual]], Theorems 1 and 2). The lower bound is information-theoretic and names no algorithm, and the upper bound is a walk-counting estimator, proved to achieve weak recovery at every $\nu > 1$.
- **The Gaussian version is exactly solvable.** Under the [[The Gaussian observation model|Gaussian observation model]] the threshold is proved exactly, and above it the estimator the theorem names is the top eigenvector of one explicit matrix $M(\xi_\star)$ that combines the graph observation and the covariates ([[deshpande2018contextual]], Theorem 6); the proof of the theorem establishes weak recovery through the maximizer of a two-vector problem (Lemma 12), and does not identify that maximizer with the eigenvector of $M(\xi_\star)$. The model is thus a case in which the spectral estimator is not merely a candidate but is proved to reach the threshold.

## What it reproduces

**The threshold, predicted by the cavity method.** In the proportional limit, the source predicts that there is an estimator whose correlation with the planted partition stays bounded away from zero if and only if the two signals add above one:

![[The partition is weakly recovered if and only if the two signals add above one]]

The prediction is derived by the cavity method of the statistical physics of mean-field models, a non-rigorous derivation; the source presents it as a prediction and confirms it rigorously only in the two corner cases $\psi = 0$ and $\zeta = 0$, the thresholds of the stochastic block model and of the spiked covariance model ([[deshpande2018contextual]], Section 2).

**The threshold, proved at large degree.** The first rigorous confirmation holds when the average degree tends to infinity: the same threshold, up to a term that vanishes with the degree, on both sides:

![[The partition is weakly recovered above the threshold up to a vanishing term at large degree]]

The proof applies the exact threshold of the Gaussian observation model to the graph model through a universality result: the mutual information of the latent partition and the data, and its derivative in the degree separation, converge to those of the Gaussian model as $\nu \to \infty$ ([[deshpande2018contextual]], Theorems 4, 5 and 6).

**The exact threshold of the Gaussian observation model.** Where the graph entries are Gaussian instead of Bernoulli, the threshold holds exactly, and above it the estimator is the top eigenvector of one explicit matrix:

![[The Gaussian observation model has the threshold at the sum of the two signals]]

Below the threshold the planted model is contiguous to the null model, so no estimator correlates with the partition; above it, the spectral estimator does. The matrix $M(\xi)$ combines the graph observation $A$ and the Gram matrix of the covariates $C^\top C$, scaled by the strength of the graph signal, which is why one threshold covers both sources of information ([[deshpande2018contextual]], Theorem 6). The proof of the theorem establishes the weak recovery through the maximizer of the two-vector problem of Lemma 12, and does not identify it with the eigenvector of $M(\xi_\star)$.

**The sharp threshold for every average degree above one.** The cavity prediction is proved without the large-degree asymptotic, for every fixed $\nu > 1$:

![[The threshold of the contextual model is sharp above average degree one]]

Below the threshold the planted model is mutually contiguous to the null model, and detection is impossible; above it the two are mutually asymptotically singular and weak recovery is possible, by an estimator that counts self-avoiding walks with covariate corrections ([[lu2020contextual]], Theorems 1 and 2). This settles, for every $\nu > 1$, the conjecture that [[deshpande2018contextual]] predicted by the cavity method; the source states that its high-degree asymptotic is unnecessary.

> [!notation]
> - $A$ — the graph observation of the theorem above: the Gaussian matrix of [[The Gaussian observation model]], in which the graph entries are Gaussian instead of Bernoulli.
> - $\psi$ — the normalized degree separation, the planted signal in the graph; the source writes it `$\lambda$`, which this wiki uses for the strength of a penalty.
> - $\gamma$ — the limit of $n/p$: the ratio of the graph's vertices to the covariate dimension; the sources write $p/n \to 1/\gamma$ (deshpande2018contextual) and $n/p \to \gamma$ (lu2020contextual), the same limit.

## What it leaves out

- **The threshold is information-theoretic.** Every statement on this page says when an estimator of the planted partition exists; none says which polynomial-time algorithm achieves it, nor whether an efficient algorithm exists in the gap between the information-theoretic threshold and what is computed. The walk-counting estimator of [[lu2020contextual]] is proved to achieve weak recovery, and the source gives its running time, `n^{O(log n)/poly(delta)}` improvable to `n^{poly(1/delta)}` by color coding (Remark 1); the linearized belief-propagation algorithm of [[deshpande2018contextual]] is analyzed only through its density evolution, a prediction.
- **Two balanced clusters, known parameters, Gaussian covariates.** The definition is the model the sources state: two clusters of approximately equal size, the three parameters fixed and known, covariates drawn from one Gaussian direction. More clusters, unequal cluster sizes, non-Gaussian covariates and unknown parameters are outside every result of this page; [[yan2020covariate]] study covariate-regularized clustering in a sparse graph with sub-Gaussian covariates in fixed dimension: Theorem 1 bounds the Frobenius error of the combined estimate when the clusters are separated by `min_k(a_k - b_k + lambda_0 nu_k) > 0`, with the bound decreasing in that separation, and Proposition 2 bounds the covariate-only error when `d_min/psi_max > max{sqrt(d), 180/sqrt(d)}`.
- **The sparse graph regime below the giant component.** The sharp threshold is proved for every $\nu > 1$; the regime $\nu \le 1$, where the graph has no giant component, is outside every statement of this page, and the corner case $\psi = 0$, $\zeta = 0$ is the trivial null model in which nothing is planted.
- **No statement about what a trained network does.** The hub entry for this page calls it the model in which graph convolutions are analysed, but no result on this page concerns an architecture: the threshold is a statement about the data and about estimators of the planted partition, and a graph neural network trained on the model is a different question, which the pages on [[Graph neural networks]] and the expressivity of message passing address.
- **The covariate dimension is high.** The results are for $p \to \infty$ with $p/n \to 1/\gamma$; the covariates are high-dimensional Gaussian vectors sharing one direction. In the fixed-dimension covariate setting of [[yan2020covariate]] the covariates are a sub-Gaussian mixture in a fixed space, with cluster-dependent spherical covariances $\sigma_k^2 I_d$, and the threshold of this page does not apply to it.