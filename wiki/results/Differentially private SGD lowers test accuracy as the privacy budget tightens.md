---
type: result
summary: On MNIST and CIFAR-10, differentially private SGD reaches lower test accuracy than non-private training, and its accuracy rises as the privacy parameter grows.
rigor: empirical
provenance: published
source: "[[abadi2016deep]]"
locator: "Sections 5.2 and 5.3"
assumes: ["[[MNIST]]", "[[CIFAR-10]]", "[[Cross-entropy loss]]", "[[Differentially private SGD (definition)]]"]
architectures: ["[[Multilayer perceptron]]", "[[Convolutional networks]]"]
unreported: ["initialization"]
quantity: "[[Population risk]]"
about: ["[[Differential privacy and memorization]]"]
review: draft
---

On MNIST, with a $60$-dimensional PCA projection and one hidden layer of $1{,}000$ ReLU units, differentially private SGD reaches $90\%$, $95\%$ and $97\%$ test accuracy at $(0.5, 10^{-5})$, $(2, 10^{-5})$ and $(8, 10^{-5})$-differential privacy, against $98.30\%$ for the same network trained without privacy. On CIFAR-10, with convolutional layers pretrained on CIFAR-100 and the softmax layer and either the top or both fully connected layers trained privately, it reaches $67\%$, $70\%$ and $73\%$ at $\varepsilon = 2, 4$ and $8$ with $\delta = 10^{-5}$, against about $80\%$ for the non-private baseline. In both experiments test accuracy rises with $\varepsilon$ and stays below the non-private baseline.

```quote
We achieve $90\%$, $95\%$, and $97\%$ test set accuracy for $(0.5,10^{-5})$, $(2,10^{-5})$, and $(8,10^{-5})$-differential privacy respectively. [...] Our baseline model uses a $60$-dimensional PCA projection layer and a single hidden layer with $1{,}000$ hidden units. Using the lot size of $600$, we can reach accuracy of $98.30\%$ in about $100$ epochs. [...] With $\delta$ set to $10^{-5}$, we achieve accuracy $67\%$, $70\%$, and $73\%$, with $\varepsilon$ being $2$, $4$, and $8$, respectively. [...] gives us approximately $80\%$ accuracy, which is our non-private baseline.
```

> [!notation]
> - $\varepsilon$ — the privacy parameter: the bound on the multiplicative change in the probability of an output.
> - $\delta$ — the failure probability: the additive amount by which the multiplicative guarantee may be violated.

## Method

The experiments train a feed-forward network on MNIST and a convolutional network on CIFAR-10 with the procedure of [[Differentially private SGD (definition)]]. On MNIST the network has a $60$-dimensional PCA projection and one hidden layer of $1{,}000$ ReLU units, the lot size is $600$ and the gradient norm is clipped at $4$; the noise scale is $2$ for the network and $4$ for the PCA projection in the small setting, $4$ and $7$ in the medium one, and $8$ and $16$ in the large one, and the learning rate starts at $0.1$ and falls linearly to $0.052$ over ten epochs. On CIFAR-10 the two convolutional layers and the two fully connected layers of the TensorFlow tutorial network are used, the convolutions are pretrained on CIFAR-100 and are not part of the private computation, and the softmax layer and either the top or both fully connected layers are trained privately, with lot sizes of $2{,}000$ or $4{,}000$, noise scale $6$ and clipping at $3$. The privacy cost of every run is computed with the moments accountant at $\delta = 10^{-5}$.

## Remarks

- The finding is for these two datasets, networks and hyperparameter settings; the paper does not vary the data distribution and does not claim a rate at which accuracy falls with $\varepsilon$.
- The CIFAR-10 result trains the convolutional layers on the public CIFAR-100 dataset, so it is not an end-to-end private computation.
- The initialization is not reported for the MNIST network, and the CIFAR-10 fully connected layers are initialized from the pretrained CIFAR-100 network; the paper gives no distribution, so the part is listed under `unreported`.
- The finding is about test accuracy, which is one minus the population risk under the 0--1 loss; it does not measure the training accuracy or the memorization of individual examples.
