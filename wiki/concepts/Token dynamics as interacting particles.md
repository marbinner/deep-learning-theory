---
type: concept
summary: "Reading the tokens of a transformer as particles that attract one another through self-attention, in a model where they converge to a single point as the depth grows, at every inverse temperature in three or more dimensions."
home: "[[Architectures]]"
prerequisites: ["[[Attention mechanism]]"]
frameworks: ["[[Optimal transport and Wasserstein gradient flows]]"]
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> A transformer's tokens can be read as particles that attract one another through self-attention, and in the model where that reading is made precise they converge to a single point as the depth grows: at every inverse temperature when the dimension is at least three, and at extreme inverse temperatures when it is two.

A transformer takes a sequence of $N$ token vectors and applies the same block of operations to all of them, layer after layer. If the layer index is read as continuous time, and layer normalization is taken to divide each token by its norm so that the tokens stay on the unit sphere, the sequence becomes $N$ points of $\mathbb{S}^{d-1}$ moving under a velocity field that is an attention-weighted average of all the others. The tokens are then the particles of a mean-field interacting particle system and self-attention is the coupling between them. The source develops this reading and shows that in it the particles converge to a single point in the regimes it analyzes; it observes that the two-time-scale behaviour it finds appears to corroborate token uniformity, over-smoothing and rank collapse in trained models ([[geshkovski2025mathematical]]).

## Intuition

The velocity of a token is a softmax over its inner products with all tokens, projected onto the sphere: token $j$ pulls token $i$ with a weight proportional to $\exp(\beta \langle x_i, x_j \rangle)$, where $\beta$ is an inverse temperature. Tokens that are already alike therefore pull each other harder, and the source describes the effect as attention selecting the particles most similar to the one being queried, which produces leaders that attract everything in their neighbourhood ([[geshkovski2025mathematical]]).

The pull has a potential: the interaction energy of [[geshkovski2025mathematical]], the average of $\exp(\beta \langle x, x' \rangle)$ over two independent draws from the distribution of tokens, divided by $2\beta$, does not decrease along the flow.

![[The interaction energy increases along the self-attention flow]]

Its global maxima are single clusters, and in the regimes of the theorems below the flow converges to one:

![[The interaction energy is largest at a single cluster]]

The inverse temperature decides how sharp the coupling is. At $\beta = 0$ every weight is equal and every token is pulled towards the mean of all tokens. As $\beta$ grows the weights concentrate on the nearest tokens, and the source notes that the convergence then becomes slow; it expects a metastable phase at large $\beta$. It proves clustering at both extremes of $\beta$, and recalls from earlier work that it holds in dimension at least three at every $\beta$ ([[geshkovski2025mathematical]]).

## The smallest model that shows it

At zero inverse temperature the coupling loses its similarity information and the flow of [[geshkovski2025mathematical]] is the mean of the tokens, projected on the sphere: every token moves towards the mean of all tokens with the same weight. The smallest case, two tokens, can be worked out by hand, and it shows the mechanism without the general argument: [[Two tokens of the self-attention flow converge to each other exponentially]].

The published theorem covers every number of tokens:

![[Tokens cluster to one point at zero inverse temperature]]

It says the same for almost every initial configuration, and the exceptions are real: the source recalls an earlier analysis in which $N-1$ tokens converge to a point and the last to its opposite, and shows that this antipodal outcome is non-generic ([[geshkovski2025mathematical]]).

## Formal statement

The model of [[geshkovski2025mathematical]] is the following flow of tokens on the sphere.

![[Self-attention flow of tokens on the sphere]]

It is the continuous-depth limit of a transformer block that keeps self-attention and normalization and drops the feed-forward layer, with the three parameter matrices set to the identity; the source calls it Eq. (SA) and analyzes the unnormalized variant with the partition function replaced by $N$ alongside it ([[geshkovski2025mathematical]]).

The quantity that the flow climbs is its interaction energy, defined as follows.

![[Interaction energy of a token configuration]]

The clustering results of the source are of two kinds. The first two are for the extremes of the inverse temperature, with the dimension and the number of tokens fixed; the case of zero inverse temperature was the one above:

![[Tokens cluster to one point for a small inverse temperature]]

![[Tokens cluster to one point for a large inverse temperature]]

The next result needs no bound on the inverse temperature, at the price of a dimension of at least three:

![[Tokens cluster at every inverse temperature in three or more dimensions]]

The last gives a rate, in the regime where there are at least as many dimensions as tokens:

![[Tokens cluster at an exponential rate when there are at least as many dimensions as tokens]]

## Evidence and limits

The evidence that the toy model says something about trained networks is numerical, and the source presents it as such. Its Figure 1 takes one prompt in the trained ALBERT XLarge v2 model and plots the histogram of pairwise inner products at successive layers: the mass at an inner product of one grows with depth, which the source reads as the progressive emergence of clusters. Its Figures 3 to 5 are simulations of the flow itself, which show a sharp transition in the probability of clustering as a function of time and inverse temperature, and metastable regions in which several clusters persist; the source states that the clustering looks qualitatively the same for random parameter matrices ([[geshkovski2025mathematical]]).

The limits are those of the model. The theorems are for parameter matrices fixed once and for all, equal to the identity in most of them and with an identity value matrix and arbitrary query and key matrices in several, for the normalized and the unnormalized flow, and in the limit of infinite depth; the source leaves the analysis of the complete transformer — its feed-forward layer, its multiple heads and its trained parameter matrices — open. Theorems 4.3 and 5.1 bound the inverse temperature, and the source notes that the exponential decay constant of the high-dimensional result is of order $\exp(-\beta)$, so the bound degenerates at large $\beta$ ([[geshkovski2025mathematical]]).

The source is explicit that the long-time limit, a single point mass, leaves no room for diversity and is at odds with what trained models do, and that its explanation is a two-time-scale picture that it cannot yet prove: a fast phase in which tokens form a few clusters, and a slow phase in which the clusters merge. It poses the existence of that metastable state as an open problem, and says that it is not able to explain the behaviour theoretically as of now ([[geshkovski2025mathematical]]). The result in dimension at least three is recalled from earlier work rather than proved in the source.

## Relation to other ideas

On the circle, that is for $d = 2$, the flow at zero inverse temperature is the Kuramoto model of coupled oscillators with all natural frequencies equal to zero, and the source develops the correspondence in its Section 7; it also poses as an open problem whether every critical point of the energy on the torus except the global maxima is a strict saddle, which would give convergence for almost every initial configuration ([[geshkovski2025mathematical]]).

The unnormalized flow is the Wasserstein gradient flow of the interaction energy, and the normalized flow is a gradient flow of the same energy for a modified metric on the space of measures; both are treated in [[Optimal transport and Wasserstein gradient flows]], and the source uses the gradient-flow structure as the main tool of its proofs ([[geshkovski2025mathematical]]).

Negating the value matrix turns the attraction into repulsion: the energy then decreases along the flow, its minimizers over configurations of $N$ points are the optimal configurations of points on the sphere, and the source relates them to the sphere-packing problem and leaves their long-time behaviour open ([[geshkovski2025mathematical]]).

The empirical counterpart of the subject is [[Rank collapse in transformers]], where stacked attention drives token representations towards a low-rank limit; the source cites token uniformity, over-smoothing and rank collapse as the observed forms of the behaviour that its model reproduces. What the model does not touch is training: the weights are fixed, and the flow says nothing about how attention learns to concentrate, which is the subject of [[Training dynamics of attention]] ([[geshkovski2025mathematical]]).
