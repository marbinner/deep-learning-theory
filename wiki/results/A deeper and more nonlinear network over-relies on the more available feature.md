---
type: result
summary: On synthetic two-feature datasets, an MLP trained by gradient descent prefers the more available feature even when it is less predictive, the bias grows with model depth, and nonlinear activations induce more bias than linear ones.
rigor: empirical
provenance: published
source: "[[herrmann2024foundations]]"
locator: "Section 4, Figures 2–3"
shows: ["[[Shortcut learning]]"]
uses: ["[[Shortcut bias (definition)]]", "[[Predictivity of a feature (definition)]]", "[[Availability of a feature (definition)]]"]
assumes: ["[[Two Gaussian mixture features with independent amplification]]"]
unreported: [regime]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Train a multilayer perceptron on a dataset whose two latent features are drawn from a class-conditional Gaussian with means $(y\mu_{\mathrm{s}}, y\mu_{\mathrm{c}})$ and correlation $\sigma_{\mathrm{sc}} = 0.6$, one feature embedded with a large amplification $\alpha_{\mathrm{s}} / \alpha_{\mathrm{c}} = 64$ and the other with a small one, and measure the [[Shortcut bias (definition)]] of the trained model by probing its decisions over the latent space: the model relies on the more available feature beyond what a Bayes-optimal classifier would. At the depth-sweep setting the more available feature is also the less predictive one, $\rho_{\mathrm{s}} = 0.85 < \rho_{\mathrm{c}} = 0.9$: given sufficiently high availability, models can prefer the less-predictive shortcut feature to the more-predictive core feature — availability can override predictivity. The bias grows as the depth of the network grows at fixed width, and nonlinear activations — ReLU or Tanh — induce more bias than linear ones at matched initialization and data; nesting a feature behind a random network increases it further.

```quote
Models prefer the more available feature, even when it is less predictive. [...] Figure 2 shows that when predictivity of the two features is matched ($\rho_{c}=\rho_{s}=0.9$), models prefer the more-available feature. And given sufficiently high availability, models can prefer the less-predictive but more-available shortcut feature to the more-predictive but less-available core feature. Availability can override predictivity.
```

## Method

Datasets are generated as in [[Two Gaussian mixture features with independent amplification]]: $d = 100$ input dimensions, class-balanced sets of 3200 training, 1000 validation and 900 probe instances, the probes a $30 \times 30$ Cartesian product over the latent space, no nesting ($\eta_{\mathrm{c}} = \eta_{\mathrm{s}} = 0$), $\rho_{\mathrm{c}} = 0.9$, $\sigma_{\mathrm{sc}} = 0.6$, and the shortcut-feature predictivity constrained to $0.5 < \rho_{\mathrm{s}} < 0.9$. The default model is an MLP of depth 8 and width 128 with ReLU hidden activations, trained with MSE loss by SGD at learning rate $10^{-2}$, batch size 64, for 100 epochs, Glorot normal initialization; each cell of the heatmaps is the mean over 10 runs. The depth sweep varies the depth and width of ReLU MLPs at $\alpha_{\mathrm{s}} / \alpha_{\mathrm{c}} = 64$, $\rho_{\mathrm{s}} = 0.85$. The activation sweep compares linear, ReLU and Tanh hidden activations of a deep MLP of width 128 and depth 2 at $\alpha_{\mathrm{s}} / \alpha_{\mathrm{c}} = 32$, $\rho_{\mathrm{s}} = \rho_{\mathrm{c}} = 0.9$, with initialization and data fixed. The nesting experiment nests the core feature behind $\eta_{\mathrm{c}}$ tanh layers of a random fully connected network at matched amplification $\alpha_{\mathrm{s}} = \alpha_{\mathrm{c}} = 0.1$ and reports the mean over 3 runs.

## Remarks

- The shortcut is defined by the design of the dataset: the feature with the larger amplification is treated as the shortcut, and the bias measures the model's over-reliance on it relative to the optimal classifier. The source does not claim that the more amplified feature is a shortcut in any natural dataset.
- The reliance is measured by probing the latent space of the framework, so the bias is a statement about the decision rule of the model, not about its internal representations.
- The finding is empirical and specific to the framework: it is a controlled demonstration that availability can override predictivity in a trained nonlinear model, and the theorems of [[A linear network is unbiased to feature availability]] and [[A one-hidden-layer ReLU network is biased toward the more available feature]] are the source's theoretical account of the same direction.
- The source does not report what happens when the two features have the same amplification but different predictivities in the other direction — a more predictive but less available feature against a less predictive but more available one is the case it studies, and the matched-predictivity case is the one where the availability effect is cleanest.