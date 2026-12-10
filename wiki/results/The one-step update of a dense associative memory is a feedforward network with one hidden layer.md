---
type: result
summary: "The one-step update of a dense associative memory, with a continuous output activation and the rectified-polynomial energies, is a feedforward network with one hidden layer whose activation is the derivative of its interaction."
rigor: heuristic
provenance: published
source: "[[krotov2016dense]]"
locator: "Section 5"
assumes: ["[[Asynchronous sign updates]]"]
independent-of: [data, target, initialization, objective]
models: ["[[Hopfield network]]"]
review: draft
---

Let a dense associative memory store $Q$ memories $\xi^\mu$ with the rectified-polynomial interaction function $F$ of Eq. (3) of [[krotov2016dense]], and let its classification neurons be updated once by the update rule of Eq. (9) of that paper, in which the sign is replaced by the continuous output activation $g = \tanh$, from the state in which all of them equal $-\varepsilon$ with $\varepsilon \to 0$ and the inverse temperature $\beta = 1/(2\varepsilon)$, the visible units clamped to the input $v$. Then the output of the memory is, to leading order in $\varepsilon$ (Eq. (10) of the source),

$$c_\alpha \approx g\!\left[ \sum_{\mu=1}^{Q} \xi^\mu_\alpha\, \varphi\!\left( \sum_{i=1}^{N} \xi^\mu_i v_i \right) \right] , \qquad \varphi(x) = F'(x) ,$$

which is exactly the update of a feedforward neural network with one hidden layer, with activation $\varphi$ from the visible to the hidden layer, the visible part $\xi^\mu_i$ of each memory as an incoming weight, the recognition part $\xi^\mu_\alpha$ as an outgoing weight, and $g$ the output activation. The expansion is justified when $\sum_i \xi^\mu_i v_i \gg \sum_\alpha \xi^\mu_\alpha x_\alpha$, which holds when the labels carry far less information than the data.

> [!notation]
> - $Q$ — the number of memories of a dense associative memory: the number of hidden units of the network it is dual to. The source writes `K`.
> - $g$ — the output activation of the one-step update of a dense associative memory: the function that replaces the sign in the update rule when the classification neurons are updated once.
> - $c_\alpha$ — the output of the classification neuron $\alpha$ of a dense associative memory after one update: the prediction of the network it is dual to.
> - $v$ — the input clamped to the visible units of a dense associative memory before its one-step update: the data presented to the network it is dual to.
> - $\varepsilon$ — the small parameter of the one-step expansion: the classification neurons are set to $-\varepsilon$ and the limit $\varepsilon \to 0$ is taken, so that the output is read off to leading order in $\varepsilon$.
> - $\beta$ — the inverse temperature of the one-step update: the source sets $\beta = 1/(2\varepsilon)$ so that the leading term of the expansion stays finite.
> - $\alpha$ — an index over the classification neurons of a dense associative memory: the neurons whose labels the memory recognises, and the output units of the dual network.
> - $r$ — the degree of a rectified polynomial used as an energy function of a dense associative memory; the activation of the dual network is its derivative, a rectified polynomial of degree $r-1$. The source writes `n`.
> - $\xi^\mu_\alpha$ — the recognition part of memory $\mu$: the part of the memory that labels its class, and the outgoing weight of hidden unit $\mu$ in the dual network.
> - $\mathrm{ReP}_r$ — the rectified polynomial of degree $r$ used as an energy function of a dense associative memory: the energy whose derivative is the rectified polynomial activation of the dual network.

```quote
Thus, the model of associative memory with one step update is equivalent to a conventional feedforward neural network with one hidden layer provided that the activation function from the visible layer to the hidden layer is equal to the derivative of the energy function $f(x)=F^{\prime}(x)$ [...] The visible part of each memory serves as an incoming weight to the hidden layer, and the recognition part of the memory serves as an outgoing weight from the hidden layer. The expansion used in (10) is justified by a condition $\sum\limits_{i=1}^{N}\xi^{\mu}_{i}v_{i}\gg\sum\limits_{\alpha=1}^{N_{c}}\xi^{\mu}_{\alpha}x_{\alpha}$, which is satisfied for most common problems, and is simply a statement that labels contain far less information than the data itself.
```

## Proof

By an expansion of the one-step update in the limit $\varepsilon \to 0$, in [[krotov2016dense]], Section 5, Eq. (10): the dominant contribution comes from the term linear in $\varepsilon$, and the argument of the output activation $g$ becomes the sum over memories of the recognition parts times the activation $\varphi = F'$ of the overlap of each memory with the clamped input.

## Remarks

- The duality is a correspondence of update rules, not a training result: in the memory the weights are set from the stored patterns, and in the classification example of [[krotov2016dense]] they are learned by backpropagation; the network that they define inherits the computational properties of the memory, such as the feature-to-prototype transition of [[krotov2016dense]], Section 4.
- The table of [[krotov2016dense]], Section 5, matches common activation functions to the powers of the energy function they correspond to: $\tanh$ and the logistic function to $F \approx x$ (degree $r=1$), ReLU to $F \sim x^2$ ($r=2$), and rectified polynomials of degree $r-1$ to $F = \mathrm{ReP}_r$.
- The source states the correspondence for the rectified polynomial energies of Eq. (3) of that paper; the continuous output $g = \tanh$ replaces the sign of the update rule of [[Asynchronous sign updates]].
- [[krotov2021large]] give the same duality from the effective theory of their dense associative memory: the hidden layer of the network is the feature layer of the memory, and the activation of the hidden layer is the derivative of the hidden-layer energy.