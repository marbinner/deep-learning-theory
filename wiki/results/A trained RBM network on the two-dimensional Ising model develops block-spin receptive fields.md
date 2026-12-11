---
type: result
summary: A four-layer restricted-Boltzmann-machine network trained on the two-dimensional Ising model just above its critical temperature develops local receptive fields whose characteristic size grows with the layer.
rigor: empirical
provenance: published
source: "[[mehta2014exact]]"
locator: "Section IV.2, Figure 3"
assumes: ["[[Nearest-neighbour Ising model]]", "[[Restricted Boltzmann machine (definition)]]"]
unreported: [initialization]
frameworks: ["[[Renormalization group and deep learning]]"]
models: ["[[Restricted Boltzmann machine]]"]
about: ["[[Renormalization group and deep learning]]"]
supports: ["[[Deep networks implement a generalized renormalization group]]"]
review: draft
---

Train a deep network of stacked [[Restricted Boltzmann machine (definition)|restricted Boltzmann machines]] on samples of the two-dimensional [[Nearest-neighbour Ising model]] just above its critical temperature, with four layers of $1600$, $400$, $100$ and $25$ binary units. Each hidden unit of a layer then couples to a local block of spins in the layer below; the blocks of one layer are of approximately the same size, and their characteristic size increases with the layer. Reconstructions from the trained network can qualitatively reproduce the macroscopic features of individual samples at a compression ratio of $64$. The source reads this local block structure, which emerges from training rather than being built in, as the network self-organizing to implement block-spin renormalization.

```quote
Inspired by our mapping between variational RG and DNNs, we applied standard deep learning techniques to samples generated from the $2$D Ising model for $J=0.408$, just above the critical temperature. $20,000$ samples were generated from a periodic $40\times 40$ $2$D Ising model using standard equilibrium Monte Carlo techniques and served as input to an RBM-based deep neural network of four layers with $1600$, $400$, $100$, and $25$ spins respectively (see Fig. 3A). [...] The architecture of the resulting DNN suggests that it is implementing a coarse-graining scheme similar to block spin renormalization (see Fig. 3). Each spin in a hidden layer couples to a local block of spins in the layer below. [...] Moreover, the size of the blocks coupling to each hidden unit in a layer are of approximately the same size (Fig. 3B,C), and the characteristic size is increasing with layer (Fig. 3D). Surprisingly, this local block spin structure emerges from the training process, suggesting the DNN is self-organizing to implement block spin renormalization.
```

> [!notation]
> - $r^{(l)}$ — the effective receptive field matrix of layer $l$, whose columns are the receptive fields of the units of that layer in the visible units. The source writes it as `r^{(l)}`.

## Method

The data are $20{,}000$ configurations of a periodic $40 \times 40$ square-lattice Ising model at $J = 0.408$, just above the transition at $J = 0.4352$, drawn by equilibrium Monte Carlo. The network is a stack of restricted Boltzmann machines with $1600$, $400$, $100$ and $25$ binary units; only the unsupervised phase is trained, with contrastive divergence for $200$ epochs, momentum $0.5$, mini-batches of $100$ and an L1 penalty of strength $2 \times 10^{-4}$ on the weights between layers in place of weight decay (Appendix A). Appendix A says that the training set is $40{,}000$ samples, where Section IV.2 says $20{,}000$. The effective receptive field of a unit in layer $l$ is computed from the weight matrices by $r^{(1)} = W^{(1)}$ and $r^{(l)} = r^{(l-1)} W^{(l)}$, and Figure 3B–D shows the fields of the $25$ top units and the $100$ middle units. Reconstructions are drawn as in the source's reference [6]. No renormalization-group flow of the couplings is measured; the evidence for the coarse-graining is the receptive fields and the reconstructions of Figure 3.

## Remarks

- The finding is what the source reports for one network on one data set at one coupling, just above the critical temperature, where the correlation length is large and block-spin coarse-graining is expected to work. It is not a statement about every network or every coupling.
- The source did not use a convolutional network, so the local block structure is not built in by the architecture (Section IV.2).
- The top layer has $25$ units against $1600$ visible units, and the compression ratio of $64$ is the ratio of the numbers of spins.
