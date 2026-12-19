---
type: result
summary: "On synthetic two-feature data, nonlinear trained models rely on the more available feature more than an optimal classifier does, and availability can override predictivity."
rigor: empirical
provenance: published
source: "[[hermann2024foundations]]"
locator: "Section 4, Figures 2 and 3; Section 5, Figure 4"
assumes: ["[[Two latent Gaussian features with one amplified as a shortcut]]"]
models: []
shows: []
unreported: []
about: ["[[Feature discovery under competition]]"]
review: draft
---

Train a model on data drawn from the generative procedure of [[Two latent Gaussian features with one amplified as a shortcut]], with the shortcut the less-predictive and more-available feature ($0.5 < \mathrm{p}_s < \mathrm{p}_c = 0.9$ and $\mathrm{a}_s / \mathrm{a}_c \geq 1$), and measure the shortcut bias of the trained model as in [[hermann2024foundations]]: the reliance of the model on the shortcut feature over that of the optimal, linear-discriminant classifier, in the latent space. Across the experiments of its Section 4 the answer is that models prefer the more-available feature, even when it is less predictive: when the predictivities of the two features are matched the models prefer the more-available feature, and given sufficiently high availability they can prefer the less-predictive shortcut to the more-predictive core feature — availability can override predictivity. The source reports the bias increasing with the depth of the network on a fixed dataset, and nonlinear activation functions inducing a larger bias than their linear counterpart. The same preference appears when availability is instantiated as the pixel footprint of an object in a synthetic image: a ResNet-18 is biased toward the more-available feature even when it is less predictive than the core feature.

```quote
Models prefer the more-available feature, even when it is less predictive. [...] Availability can override predictivity. [...] As shown in Figure 3A, we find that bias increases as a function of model depth when dataset is held fixed. [...] As indicated in Figure 3B, nonlinear activation functions induce a larger shortcut bias than their linear counterpart. [...] ResNet18 is biased toward the more available shortcut feature even when it is less predictive than the core feature.
```

> [!notation]
> - $\mathrm{p}_s$ — the predictivity of the shortcut feature: the probability that the label equals the sign of the shortcut feature, as declared in [[Two latent Gaussian features with one amplified as a shortcut]]; the same symbol with the subscript $c$ names the core feature there.
> - $\mathrm{a}_s$ — the amplification of the shortcut feature, as declared in the same note; the same symbol with the subscript $c$ names the core feature there.

## Method

The source samples class-balanced datasets with 3200 train instances, 1000 validation instances and 900 probe instances covering the latent space, with input dimension $100$, nesting zero for both features, core predictivity $0.9$ and correlation $0.6$ between the two features, and varies the predictivity of the shortcut under the constraint $0.5 < \mathrm{p}_s < \mathrm{p}_c$ and the amplification ratio so that the shortcut is at least as available as the core; results are means over 10 runs (Section 4). Reliance is measured by probing the model over the latent space and comparing its alignment with decision boundaries based only on the shortcut and only on the core feature (Section 3). The depth experiment trains MLPs with ReLU activations at amplification ratio 64 and shortcut predictivity $0.85$ across depths and widths (Figure 3A); the activation experiment compares three hidden activation functions at matched predictivity and amplification ratio 32 in a deep MLP of width 128 and depth 2 (Figure 3B), and compares linear and ReLU activations across availabilities and predictivities in single-hidden-layer MLPs (Figure 3C), whose tanh companion is the single-hidden-layer MLP with a tanh hidden activation of Figure B.1, with settings matching Figure 3C; the image experiment forms $224 \times 224$ images in which a circle and a square carry the two features and availability is the pixel footprint (Section 5, Figure 4).

## Remarks

- The finding is about trained models on synthetic data, not a theorem: the source's theory (Theorems 3 and 4 of [[hermann2024foundations]]) covers the kernel regime of two-layer fully connected networks, and the experiments reach deeper MLPs and a ResNet-18.
- The source trains with a default architecture and optimizer and reports means over 10 runs: an MLP of depth 8 and width 128 with ReLU activations, MSE loss, SGD with batch size 64 and learning rate $10^{-2}$, and Glorot Normal weight initialization (Appendix C.3); the image experiment uses a randomly initialized ResNet-18 with MSE loss and Adam (Appendix C.4).
- Some degree of reliance on the shortcut feature can be Bayes optimal when the two features are correlated; the source therefore measures reliance relative to that of an optimal classifier (Section 3).
- The source also reports that feature nesting increases shortcut bias (Appendix C.3); the theory of Section 6 does not treat nesting, and the Section 4 experiments set the nesting of both features to zero.
- On [[Feature discovery under competition]]: in the setting of this result — the two-feature Gaussian mixture of [[Two latent Gaussian features with one amplified as a shortcut]], where the shortcut is the less-predictive and more-available feature — it measures one direction of the question: across the experiments of Section 4, trained models rely on the more-available feature beyond what an optimal, linear-discriminant classifier does, and given sufficiently high availability they can prefer the less-predictive shortcut to the more-predictive core, so availability can override predictivity in deciding which feature the trained model relies on.