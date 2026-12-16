---
type: open-problem
summary: "How wide must a message-passing network be to recover a distant signal across a narrow cut in a noisy graph?"
home: "[[Open problems]]"
prerequisites: ["[[Oversquashing (definition)]]", "[[Message-passing GNN]]"]
status: open
review: draft
---

> [!open]
> How wide must a message-passing network be to recover a distant signal across a narrow cut in a noisy graph?

## The question

Take a finite undirected connected graph $G$ with a narrow cut: a partition of its nodes into two sides with few edges crossing between them, measured by a small [[Cheeger constant]] $\mathrm{Ch}(G)$ or by a small number of cut edges relative to the volume of the smaller side. Put a source node $u$ on one side and a target node $v$ on the other at graph distance $r$. The feature at $u$ carries a distant signal, and the graph or its features are noisy, so the signal reaching $v$ is corrupted by noise along the cut and on the paths between the two nodes. The question asks how the width $m$ of a message-passing network of depth $L$ ([[Message-passing network with residual and aggregation weights]]) must scale with the cut, the distance $r$, the noise level and the depth for the representation at $v$ to recover the signal from $u$ rather than the noise.

No source opened for this page states this question as a formal conjecture or theorem. The sensitivity theory of [[digiovanni2023oversquashing]] is noise-free, has no noise model, and bounds the Jacobian of any message-passing network in its class rather than the error or information recovered by a trained network; its Jacobian bounds of Section 3 hold for every network in the class, while its topology bounds of Section 5, on the access time, the commute time and the Cheeger constant, hold in expectation over activation patterns. A precise statement is missing two ingredients: a noise model, such as random edge deletion, additive feature noise or label noise, and a criterion for recovery, such as an upper bound on the output error at $v$ under that noise, or a lower bound on the sensitivity that holds uniformly over the noise. Without them, "a narrow cut" is only a qualitative condition on the [[Cheeger constant]] or the cut size, and "recover a distant signal" is not a quantitative property.

## What is known

What is known is a set of proved bounds on the Jacobian of message-passing networks, together with a worked sensitivity analysis of how width, depth and topology enter those bounds. They are upper bounds on sensitivity for the network class, not recovery guarantees on noisy graphs. They extend the earlier adjacency-power sensitivity bound ([[The dependence on a distant feature decays with a power of the adjacency]]) and go beyond the two-hop curvature bound ([[Negatively curved edges cause over-squashing]]), shedding further light on the relation between over-squashing and curvature.

The first result shows how width enters the sensitivity of a node to an input feature.

![[Width enters the sensitivity bound of a message-passing network]]

The theorem shows that, in the class of [[Message-passing network with residual and aggregation weights|message-passing networks with residual and aggregation weights]], a wider network multiplies the sensitivity bound by the model factor $c_{\varphi} \omega m$ raised to the depth $L$. [[digiovanni2023oversquashing]] reads this as a confirmation that hidden width can mitigate over-squashing: when the topology term $(S_{\mathrm{r},\mathrm{a}}^L)_{vu}$ decays exponentially with the depth $L$, increasing the width $m$ can compensate for it. The same source stresses the limitation: the factor is global, so it raises the sensitivity of every pair of nodes rather than targeting the cut, and increasing width or weight scale may worsen generalization by overfitting.

The next two results show that depth does not remove the obstruction: with $A = D^{-1/2} A_0 D^{-1/2}$ and $c_{\mathrm{a}} \le 1$, at depth comparable to the distance the sensitivity bound decays with the distance when $2 c_{\varphi} \omega m < \operatorname{deg}_{\min}(G)$ and the number of walks between the nodes is small, while with $A = D^{-1/2} A_0 D^{-1/2}$, at larger depth the gradients of the loss decay when $c_{\varphi}\mu(c_{\mathrm{r}}+c_{\mathrm{a}}) < 1$.

![[Over-squashing occurs between distant nodes at depth comparable to their distance]]

![[Deep message-passing networks suffer vanishing gradients]]

Together they leave only an intermediate range of depth in which depth might help, and the source states the following conjecture about the limit of that range.

![[A topology-dependent distance threshold for message-passing networks]]

Two later papers bear on the conjecture from either side, without resolving it. [[digiovanni2024power]] measures over-squashing by the second-order mixing an MPNN induces between two nodes and proves a necessary condition on the depth: a network that produces the mixing a task requires between two nodes has depth at least the commute time of the pair over four times a bound on the message function, plus a term in the required mixing, and at least a multiple of the commute time when that mixing is large enough, which is the source's own reading.

![[A message-passing network mixing distant nodes is at least a constant times their commute time deep]]

The bound grows with the commute time of the pair, and the source draws out one case of it: on a [[Cut-edge|cut-edge]], two nodes at distance one whose commute time is $2\lvert E \rvert$, it says MPNNs may need a depth of the order of the number of edges of the graph to mix their features.

![[A cut-edge forces a message-passing network to be as deep as the graph has edges]]

Neither result states a distance beyond which no number of layers suffices: the first lets the depth grow with the graph, and the source never names a threshold uniform in the depth. [[mishayev2025short]] gives an example on the other side: for every $r$ the ring transfer task at radius $r$ needs at least $r$ iterations, yet for every $r$ there is an MPNN whose feature dimension does not depend on $r$ that solves it exactly. Neither paper mentions the conjecture, and this article reads the example as bearing on it: the conjecture is stated per graph, with a threshold that depends on the topology of that graph, so a result that holds at every radius of a family of graphs says nothing about the threshold of a given graph.

![[A ring transfer task needs r iterations but a feature dimension independent of r]]

The source reads its family as separating two mechanisms it calls distinct: the bottleneck effect, which it shows arises at short range, and the vanishing gradient, which it associates with long-range tasks. Its Two-Radius problem carries the bottleneck to radius two. The conjecture concerns the distance threshold at bounded width and Lipschitz regularity, and neither paper mentions it; what this article takes from the two is that the topology that matters is the commute time of the pair, from [[digiovanni2024power]], and that a task at large distance can still be solved by a network whose feature dimension does not grow with it, from [[mishayev2025short]].

The remainder of the source's theory concerns the graph topology. It defines the [[access time of a random walk]] and the [[commute time of a random walk]], and bounds the [[Jacobian obstruction]] of a pair of nodes by them.

![[High access time lower-bounds the Jacobian obstruction]]

![[Commute time bounds the symmetric Jacobian obstruction]]

![[A larger Cheeger constant bounds the symmetric Jacobian obstruction]]

The topology results say that a large commute time between $v$ and $u$ forces a large symmetric obstruction, and that the obstruction between every pair is bounded above by a constant over the square of the [[Cheeger constant]]. The source notes that a small Cheeger constant means that the graph has two communities separated by few edges, and that over-squashing is expected if information must travel from one community to the other; the corollary says the obstruction decreases as the Cheeger constant grows. These bounds hold in expectation over activation patterns and are independent of the depth up to an exponentially decaying error; they do not mention the width except through the singular values of the weight matrices.

[[digiovanni2023oversquashing]] also reports synthetic graph-transfer experiments on the CrossedRing, Ring and CliquePath topologies (Section 3 and Section 4.1, Figures 2 and 3): increasing the hidden dimension lets a graph convolutional network solve larger source-to-target distances, and CliquePath is harder than Ring, which is harder than CrossedRing, in the order predicted by the walk and commute-time bounds. The experiments are on synthetic tasks without a noise model and do not measure a width threshold for recovering a noisy signal across a cut.

## What a solution would have to show

A solution would have to supply the following missing pieces.

1. **A noise model and a recovery criterion.** It would specify how noise enters the graph or the features (for instance, independent deletion of edges with probability $p$, additive Gaussian noise on the node features, or noisy labels) and what it means to recover the signal at $v$: for example, that the prediction or representation at $v$ has error at most $\varepsilon$ for every input differing at $u$, or that a lower bound on the sensitivity across the cut holds uniformly over the noise. The existing statements are independent of the target, initialization and algorithm, and of the objective except that the vanishing-gradient theorem assumes a quadratic loss; the topology bounds assume a simple non-bipartite graph, and a noisy-cut version must say which of these it fixes.

2. **A lower bound on width, or a matching upper bound.** The width theorem gives a sufficient condition for the upper bound on sensitivity not to decay: $m$ enters the factor $c_{\varphi}\omega m$, so for a fixed graph and depth the decay can be offset by making $m$ large relative to the inverse of that factor. That is an upper-bound argument only. A solution would have to show that below some width no message-passing network of any depth can recover the signal across the cut, and how that threshold scales with the cut size, the Cheeger constant, the graph volume and the distance $r$. The source gives no lower bound on width; its conjecture above concerns a distance threshold at bounded width and Lipschitz regularity, not the width needed for a given noisy cut.

3. **The interaction of width, depth and noise.** From the vanishing-gradient theorem, a network cannot simply become arbitrarily deep: when $c_{\varphi}\mu(c_{\mathrm{r}}+c_{\mathrm{a}})<1$ the gradient of the loss decays exponentially with depth. A solution would have to state how width and depth trade off to recover the signal despite noise, or prove that no width helps at depths in the vanishing-gradient regime. It would also have to ask how a wide network would amplify noise, which the source's noise-free bounds do not model, and how the global sensitivity increase, which raises sensitivity for all pairs rather than targeting the cut, would affect recovery.

4. **Trained networks and samples.** The proved results concern every network in the class with given Jacobian or weight bounds, not a network found by a training algorithm, and the source's experiments are synthetic and noise-free. A solution would have to connect the width threshold to generalization or sample complexity, since [[digiovanni2023oversquashing]] itself warns that increasing width to widen the sensitivity bound can overfit and worsen generalization.

## Approaches tried

**Jacobian sensitivity and width.** The direct approach starts from the chain rule for the layered update and bounds the Jacobian by the product of the Lipschitz constant, the weight scale and the width, times a power of the [[message-passing matrix]], as in [[Width enters the sensitivity bound of a message-passing network]]. [[digiovanni2023oversquashing]] extends the earlier analysis of [[The dependence on a distant feature decays with a power of the adjacency]] from scalar to vector features and arbitrary width, and obtains the width result above. On synthetic graph-transfer tasks, increasing the hidden dimension improves performance at larger distances across three topologies. The approach stops at a worst-case upper bound: it does not prove that training finds wide weights that recover a signal, it has no noise model, and it contains no cut-dependent lower bound on the width.

**Depth and the vanishing-gradient boundary.** [[digiovanni2023oversquashing]] also analyzes the two regimes of depth: with $c_{\mathrm{a}} \le 1$, shallow networks with depth comparable to the source-to-target distance have a Jacobian decaying exponentially in the distance when the model factor is small relative to the minimum degree and the nodes are badly connected, meaning the number of walks between them is small; deep networks have gradients decaying exponentially when the spectral-norm condition holds. The paper leaves the intermediate regime open and states the topology-dependent distance conjecture embedded above. This line explains why depth alone cannot solve the problem, but it does not determine how much width is needed at a fixed noise level or across a narrow cut.

**Random walks, commute time and spectral rewiring.** The topology analysis relates over-squashing to access time and commute time and proves the Cheeger-constant upper bound on the obstruction. It explains why spatial and spectral rewirings that shorten paths or increase the Cheeger constant can alleviate over-squashing ([[Graph rewiring by curvature improves node classification and preserves the graph]] is one spatial example in the earlier curvature line). The bounds hold for message-passing networks that weight every edge equally up to degree normalization, in expectation over activation paths, and say nothing about noise or about the width needed when the cut and the signal are noisy. The source explicitly leaves attention, gating and readout resolution for future work.

**Curvature-based local analysis.** Earlier work measured the bottleneck by the Balanced Forman curvature of edges and proved that negatively curved edges make nodes two hops away depend only weakly on an endpoint feature ([[Negatively curved edges cause over-squashing]]). That approach is local, applies for propagation up to two hops, and treats the graph as fixed and noiseless; it does not answer the width question across a distant cut with noise.
