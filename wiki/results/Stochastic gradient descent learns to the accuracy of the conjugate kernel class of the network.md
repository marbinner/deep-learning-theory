---
type: result
summary: SGD on a network that realizes a computation skeleton enough times, with a zero-initialized prediction layer, reaches a step whose expected loss is at most the best loss of a bounded-norm function of the conjugate kernel space plus epsilon.
rigor: proved
kind: theorem
provenance: published
source: "[[daniely2017sgd]]"
locator: "Theorem 1"
assumes: ["[[C-bounded activations with bounded derivatives]]"]
independent-of: [data, target, objective]
architectures: ["[[Multilayer perceptron]]"]
uses: ["[[Conjugate kernel (definition)]]"]
about: ["[[Conjugate kernel]]"]
review: draft
---

Let a fully connected network realize a computation skeleton $\mathcal{S}$ whose every activation meets [[C-bounded activations with bounded derivatives]], with replication $r$ and $q$ outputs: the network is the $(r,q)$-fold realization $\mathcal{N}(\mathcal{S}, r, q)$ of the skeleton, its weights drawn at random with the $\beta$-biased Xavier scaling of the source, for a fixed bias parameter $0 \leq \beta \leq 1$, and its prediction layer initialized at zero. Train it by mini-batch stochastic gradient descent (the source's Algorithm 1) on a 1-Lipschitz convex loss, with learning rate $\eta = \eta'/r$ for $\eta' \lesssim \varepsilon/(\mathcal{C}'(\mathcal{S}))^{2}$, $T \gtrsim M^{2}/(\eta' \varepsilon)$ steps, batch size $B$ arbitrary, and replication

$$r \gtrsim \frac{C^{4} (T \eta')^{2} M^{2} \left(\mathcal{C}'(\mathcal{S})\right)^{4} \log\left(\frac{C |\mathcal{S}|}{\varepsilon \delta}\right)}{\varepsilon^{2}} + d.$$

Then with probability at least $1 - \delta$ over the initial weights there is a step $t \in [T]$ whose expected loss satisfies

$$\mathbb{E}\, \mathcal{L}_{\mathcal{D}}(\mathbf{w}^{t}) \leq \min_{h \in \mathcal{H}^{q}_{\mathcal{S}},\, \lVert h \rVert_{\mathcal{S}} \leq M} \mathcal{L}_{\mathcal{D}}(h) + \varepsilon,$$

the expectation over the training examples. The space $\mathcal{H}_{\mathcal{S}}$ is the space of [[daniely2017sgd]]: the reproducing kernel Hilbert space of the compositional kernel $\kappa^{\beta}_{\mathcal{S}}$ of Definition 4 of that paper, whose recursion over the nodes of the skeleton carries the bias parameter $\beta$ inside the argument of the conjugate activation; the source cites [[daniely2016toward]] for this kernel space. The bound $\mathcal{C}'(\mathcal{S}) = (4C)^{\mathrm{opt}(\mathcal{S})} \sqrt{\mathrm{comp}(\mathcal{S})}$ depends on the skeleton only through its depth $\mathrm{opt}(\mathcal{S})$ and its composition $\mathrm{comp}(\mathcal{S})$, and is polynomial in the input dimension for constant-depth skeletons whose maximal degree is polynomial in the input dimension, and also for various log-depth skeletons such as fully connected ones; there the $C$ of the bound is the minimal number for which all the activations are $C$-Lipschitz and satisfy $|\varphi(0)| \leq C$ (the source, after the definition of the complexity of the skeleton).

```quote
Suppose that all activations are $C$-bounded. Let $M,\epsilon>0$. Suppose that we run algorithm 1 on the network ${\cal N}({\cal S},r,k)$ with the following parameters: [...] Then, w.p. $\geq 1-\delta$ over the choice of the initial weights, there is $t\in[T]$ such that $\E{\cal L}_{\cal D}({\mathbf{w}}^{t})\leq\min_{{\mathbf{h}}\in{\cal H}^{k}_{\cal S},\;\|{\mathbf{h}}\|_{\cal S}\leq M}{\cal L}_{\cal D}({\mathbf{h}})+\epsilon$. Here, the expectation is over the training examples.
```

> [!notation]
> - $\mathcal{S}$ — the computation skeleton the network realizes; $|\mathcal{S}|$ its number of nodes.
> - $r$ — the replication: every node of the skeleton is realized by $r$ independent units of the network.
> - $q$ — the number of outputs of the network; the source writes it `k`.
> - $C$ — the constant of [[daniely2017sgd]] that bounds the activation and its first two derivatives, the bound itself: the three norms bounded by $C$; the source takes it to be the minimal such number.
> - $M$ — the bound on the norm of the functions of the conjugate kernel space that the loss is compared with.
> - $\delta$ — the failure probability: the statement holds with probability at least $1 - \delta$ over the initial weights.
> - $\varepsilon$ — the accuracy of the approximation, in the value of the expected loss.
> - $T$ — the number of steps of the training.
> - $\mathcal{C}'(\mathcal{S})$ — the complexity of the skeleton, $(4C)^{\mathrm{opt}(\mathcal{S})} \sqrt{\mathrm{comp}(\mathcal{S})}$, from its depth and its composition, with $C$ the minimal number for which all the activations are $C$-Lipschitz and satisfy $|\varphi(0)| \leq C$.
> - $\mathrm{opt}(\mathcal{S})$ — the depth of the skeleton: the maximal length of a path from an input node to a node of $\mathcal{S}$.
> - $\mathrm{comp}(\mathcal{S})$ — the composition of the skeleton, the product over its layers of the maximum of $\deg(v)+1$ over its nodes of that layer.
> - $v$ — a node of the skeleton; $\deg(v)$ its in-degree.
> - $\mathbf{w}^{t}$ — the weights of the network at step $t$ of the training.
> - $h$ — a function of the conjugate kernel space $\mathcal{H}_{\mathcal{S}}$; $\lVert \cdot \rVert_{\mathcal{S}}$ its norm, and $\mathcal{H}^{q}_{\mathcal{S}}$ the space of $q$-tuples of such functions.
> - $\kappa$ — a kernel on pairs of inputs: $\kappa^{\beta}_{\mathcal{S}}$ is the compositional kernel of the skeleton $\mathcal{S}$ with bias parameter $\beta$, defined by induction on its nodes in Definition 4 of [[daniely2017sgd]].

## Proof

The source proves it in Section 3 (Theorem 1): the proof runs the stochastic gradient descent of Algorithm 1 on the $(r,q)$-fold realization of the skeleton, and compares the trained network with the best bounded-norm function of the conjugate kernel space through the closeness of the empirical kernel of the random initialization to the compositional kernel of the skeleton, which the companion paper of the same authors establishes (Theorem 2 of [[daniely2016toward]]).

## Remarks

- The guarantee is on the existence of a step $t \in [T]$ whose expected loss is competitive; it is not a guarantee about the last iterate, and the expectation of the loss is over the training examples, fresh at every step.
- The bound on $r$ is polynomial only for skeletons whose depth and degrees make $\mathcal{C}'(\mathcal{S})$ polynomial in the input dimension: fully connected skeletons of depth between $2$ and $\log n$, and layered skeletons with constantly many layers that are not fully connected.
- The source proves the same statement for ReLU activations with $\mathcal{C}'(\mathcal{S}) = (\sqrt{32})^{\mathrm{opt}(\mathcal{S})} \sqrt{\mathrm{comp}(\mathcal{S})}$ (Theorem 2), whose bound on $r$ carries no $C^4$ factor and no $C$ inside the logarithm that Theorem 1's bound carries, and, with a randomly initialized prediction layer, on separable data with the logistic loss a guarantee on the 0–1 loss (Theorem 3).
- As corollaries the source derives that for fully connected skeletons of depth between $2$ and $\log n$, stochastic gradient descent learns in polynomial time constant-degree polynomials with coefficients bounded by a polynomial in $n$ (Corollary 4), and that on the sphere it learns any continuous function when the replication and the number of steps are large enough, though not necessarily in polynomial time (Corollary 5).