---
type: open-problem
summary: "Given feature frequencies and pairwise correlations, when are higher-order statistics necessary to predict which features share a direction?"
home: "[[Open problems]]"
prerequisites: []
status: open
review: draft
---

> [!open]
> Given the marginal frequencies and pairwise covariance of a set of features, and a fixed autoencoder architecture, objective, width and training regime, when do higher-order statistics of the feature distribution change which features come to share a direction?

> [!notation]
> - $E$ — the encoder matrix of a [[Tied-weight autoencoder]]; its columns are the directions of the features.
> - $\mu$ — the distribution of the feature vector.
> - $P$ — the matrix $E^\top E$, whose entries are inner products between feature directions.
> - $\rho_j^2$ — the [[Per-feature coefficient of determination]] of feature $j$.
> - $\varepsilon$ — the reconstruction tolerance in the definitions of [[Linear superposition|linear]] and [[Non-linear superposition|non-linear superposition]].

## The question

Let a feature vector $x \in \mathbb{R}^d$ be drawn from a distribution $\mu$. The statistics of first and second order are its marginal firing frequencies and means, $\mathbb{E}[x_j]$, and its covariance matrix $\Sigma = \mathbb{E}[(x-\mathbb{E}x)(x-\mathbb{E}x)^\top]$, equivalently its pairwise correlations together with the marginal variances. Statistics of order three and higher specify the rest of the joint law: three-way and four-way co-activation probabilities, and the dependence of one feature on a combination of others beyond its pairwise correlations. For binary bag-of-words features, for example, fixing the frequencies and all pairwise co-occurrence rates still leaves the distribution of larger co-activating sets undetermined.

A trained [[Tied-weight autoencoder]] gives each feature a direction, the corresponding column of its encoder $E$, and the learned geometry is read from the inner products $P_{jk}=\langle E_{\cdot,j},E_{\cdot,k}\rangle$ and from whether features are recoverable linearly or only non-linearly from the latent code. For a fixed width $m$, activation $\varphi$, reconstruction loss, weight decay and training procedure, the question asks when the map
$$\mu \longmapsto \text{the learned feature geometry }E E^\top \text{ or } E^\top E$$
depends only on the marginal frequencies and pairwise covariance of $\mu$, and when two feature laws with the same first two moments but different higher-order co-activation produce different sharing of directions. "Higher-order statistics are necessary" here means that no function of the marginals and covariance alone predicts the geometry: there exist two such laws with the same first two moments and different geometry, or the dependence cannot be bounded without higher moments. A complete answer must also say what "share a direction" means: non-orthogonal feature columns, membership in a common low-dimensional eigenspace, or the paper's linear versus non-linear version of superposition.

![[Per-feature coefficient of determination]]

![[Linear superposition]]

![[Non-linear superposition]]

No paper states this exact question as a conjecture, so this page states no conjecture of its own. What is missing for a precise statement is a theorem or a controlled experiment on a named architecture and objective that compares two feature laws with identical marginal frequencies and identical pairwise covariance but different higher-order co-activation, and measures the resulting difference in learned feature directions.

## What is known

The known results fall into two groups. For a linear autoencoder the optimal reconstruction map is an orthogonal projection determined entirely by the feature covariance, so in that setting higher-order statistics are not needed to predict the optimal geometry. Two studies of correlated features make the distributional restriction explicit: one uses correlated bundles whose pairwise covariance already reflects the shared activity indicator, and the other uses exchangeable activations where all pairwise correlations are determined by the mean and variance of the active-feature count and notes that the active-count distribution is not determined by its mean and variance.

### Linear autoencoders: the covariance determines the optimum

At a global minimum of the expected squared reconstruction error of a linear [[Tied-weight autoencoder]] with bottleneck $m$, the optimal reconstruction map is the orthogonal projector onto the top $m$ principal components of the feature covariance. The interference on feature $j$ then splits into a term proportional to its own signal and a residual:

![[Interference in a linear autoencoder is proportional to the signal when the feature covariance has rank at most the bottleneck]]

When the covariance has rank at most $m$, the residual vanishes and the interference is $(1-P_{jj})x_j$; the off-diagonal inner products between feature directions are the entries of a principal-component projector computed from $\Sigma$. Thus in the linear model all questions about which directions overlap and with what sign are answered by the covariance, and higher-order statistics do not enter the global optimum. With a finite sample, the sample covariance replaces the population covariance, and the source notes that out-of-distribution correlations can misalign the interference with the signal. The classical linear-autoencoder result for sample data is [[The reconstruction loss of a linear autoencoder is minimized by the orthogonal projection onto the top principal subspace|the projection theorem]], and the source's result in Section 3.1 specializes it to the tied-weight model and rewrites interference in terms of the covariance.

For a tied-weight autoencoder, the source compares the squared weight norms required by the interference-filtering and constructive-interference solutions:

![[Weight decay favors low-rank constructive interference in a tied-weight autoencoder]]

That argument is heuristic and concerns the low-rank projection versus feature-by-feature filtering; it does not prove that a trained rectified model reaches the low-rank solution.

### Rectified autoencoders: covariance-shaped geometry and joint context

For a rectified output $\hat x=\varphi(E^\top E x+\nu)$, the expected reconstruction error is an expectation of a nonlinear function of the whole feature vector $x$. The experiments below show that trained rectified autoencoders often inherit geometry from covariance, but they also show context-dependent reconstruction that uses which features are jointly active.

The first experiment uses a synthetic dataset whose covariance is cyclic:

![[Synthetic months data]]

![[ReLU autoencoders on cyclic correlated features use principal components at tight bottlenecks and antipodal pairs at wider ones]]

In this experiment the feature law is fixed and only the bottleneck width changes: a tight bottleneck yields the circular principal-component geometry, while wider bottlenecks yield antipodal pairs filtered by the ReLU. The same covariance can therefore coexist with two different geometries in two width regimes.

The source's main text experiment uses [[Bag-of-words superposition data|bag-of-words superposition data]] built from WikiText-103:

![[Bag-of-words superposition data]]

![[Semantic clustering in a ReLU autoencoder on text weakens with width and returns under weight decay]]

The source reads the disappearance and return of semantic clusters as evidence that constructive interference under compression organizes features into shared directions, and that weight decay favors the low-rank solution:

![[A ReLU autoencoder on text recovers the cyclic covariance geometry of month words and places them in linear superposition]]

The source traces the months' learned geometry to their covariance: the empirical correlation matrix of the month features is cyclic, principal components of the data and of the learned month directions both form circles, and a linear decoder recovers the month features with coefficient of determination $0.98\pm0.00015$.

The source also reports that gains from correlation and filtering from the rectifier coexist in the same feature:

![[Constructive interference and interference filtering coexist in a ReLU autoencoder on text]]

In that experiment the one-hot setting is not the best setting: contextual co-activation improves reconstruction for most samples, while the ReLU and a negative bias suppress false positives when a similar context appears without the target.

Frequencies and correlations vary across words within one model:

![[Frequent words are over-represented in linear superposition while rarer words are in non-linear superposition]]

Here frequency heterogeneity is offered as an interpretation, and the months versus Roman-numeral comparison shows that groups with different covariance structure lose their ordered structure at different widths.

The next experiment makes the correlation law synthetic and explicit, but still of a special kind:

![[Correlated features in a ReLU output model prefer orthogonal directions, then positive interference, then a principal component]]

In those correlated feature sets, all features of a bundle share one zero/nonzero indicator, while anticorrelated features never co-activate within a set. The experiment shows the qualitative preference order of the ReLU output model.

Finally, the exchangeable-correlated study varies the distribution of the number of active features:

![[Exchangeable correlated features]]

![[Increasing activation-count variance raises critical width and loss for exchangeable correlated features]]

Under exchangeability every marginal firing probability and every pairwise covariance is determined by the mean and variance of the active-feature count, and the result shows that increasing that variance raises the critical width and the full-representation loss. The source explicitly notes that the distribution of the active count is not determined by its mean and variance and restricts to a Pólya–Eggenberger urn family.


## What a solution would have to show

A solution should make the question precise for a fixed architecture and objective and then establish when the learned geometry factors through the first two moments. Three things are needed.

1. **A defined target of prediction and a defined class of laws.** The statement must fix the architecture (tied or untied, linear or rectified, width $m$), the objective (squared reconstruction error and any weight decay), and the output that counts as feature sharing: the matrix of inner products between feature directions at the global optimum, the subspaces occupied by features, or the binary classification into linear and non-linear superposition at a stated tolerance $\varepsilon$. It must also fix the class of feature laws considered, such as binary vectors with given marginals or bounded support, because for jointly Gaussian features the mean and covariance already determine the entire law and no independent higher-order statistic exists. The question is substantive for laws such as binary bag-of-words vectors, where the same first two moments allow many different three-way and higher-order co-activations.

2. **A separation or a factorization theorem.** For the chosen class, a solution should either prove that the optimal learned geometry is a function of the marginal frequencies and covariance alone, or exhibit two laws with the same frequencies and pairwise covariance and different higher-order co-activation whose trained models share directions differently. For the positive direction, a theorem would identify what property of the nonlinearity, width, regularizer or sparsity makes higher-order terms cancel, vanish or not affect the relevant inner products. For the negative direction, a construction of two laws with identical first two moments and a proof or controlled measurement that the learned Gram matrix or superposition classification differs would settle necessity. The linear result above is the trivial factorization case: the optimum is already a function of the covariance.

3. **A statement about training, not only about the global optimum.** The experiments in the sources train by gradient descent or an unreported optimizer; the weight-decay preference is a norm heuristic. A solution should distinguish what follows for the population optimum from what follows for a finite run: initialization, optimizer, learning rate and stopping time can select among geometries. Either prove the result for the global minimum and state that as scope, or measure the learned geometry across seeds and optimizers on the two matched feature laws, reporting the inner-product matrices or feature-wise superposition scores rather than only qualitative UMAP projections.

## Approaches tried

- **Covariance, principal components and constructive interference** ([[prieto2026from]]). Formalizes linear versus non-linear superposition and bag-of-words superposition, proves that a linear autoencoder's interference becomes proportional to the signal when the feature covariance has rank at most the bottleneck, argues heuristically that weight decay and a tight bottleneck favor that low-rank solution by comparing squared weight norms, and trains linear and ReLU autoencoders on synthetic cyclic data and ReLU autoencoders on WikiText-103 bag-of-words data. It reaches semantic clusters, circular month geometry, linear-decoder recovery of the months, coexistence of constructive interference and ReLU filtering, and frequency-dependent mixtures of linear and non-linear superposition. Its limitations section says it does not yet provide a complete mathematical characterization of when constructive interference or interference filtering dominates.
- **Correlated and anticorrelated feature sets in the ReLU output model** ([[elhage2022superposition]]). Trains small tied-weight ReLU output models on correlated bundles, whose members share a zero/nonzero indicator, and on anticorrelated sets, where at most one member is active; it reports the preference for orthogonal local bases, then positive interference, then collapse to a principal component, with the opposite preference for anticorrelated features. It goes as far as empirical phase diagrams and local almost-orthogonal bases.
- **Exchangeable correlated features in the toy model** ([[guo2026emergent]]). Derives a partial random projection approximation for the transition from partial to full representation and tests it on the toy model, varying firing-probability non-uniformity and the variance of the number of active features under exchangeability. It finds that higher variance raises the critical width and the loss in the full-representation phase, and stops at exchangeable laws built from Pólya–Eggenberger urn distributions: it notes that the mean and variance do not determine the active-count distribution, treats non-uniformity only at moderate strength, and uses a Gaussian crosstalk approximation in its theory.
