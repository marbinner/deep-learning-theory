---
type: result
summary: "On MiniAlexNet trained on CIFAR-10, lowering the batch size from 500 to 2 moves the layers' spectra from Random-like to a shape consistent with Heavy-Tailed while the test accuracy rises: the generalization gap in the spectrum."
rigor: empirical
provenance: published
source: "[[martin2018implicit]]"
locator: "Section 7, Figures 29 to 31"
assumes: ["[[CIFAR-10]]", "[[Stochastic gradient descent with momentum]]", "[[No explicit regularization]]"]
unreported: [regime]
shows: ["[[Heavy-tailed self-regularization]]"]
quantity: ["[[Power-law exponent of a weight spectrum]]"]
frameworks: ["[[Random matrix theory]]"]
architectures: ["[[Convolutional networks]]"]
about: ["[[Heavy-tailed self-regularization]]"]
review: draft
---

Train MiniAlexNet — the small convolutional network of Section 6 of the source, two convolutional layers with batch normalization and max pooling, then two fully connected layers with ReLU, then a final fully connected layer of ten nodes with softmax — on [[CIFAR-10]] with [[Stochastic gradient descent with momentum|stochastic gradient descent with momentum]], at [[No explicit regularization]], and vary only the batch size, over $b \in \{500, 250, 100, 50, 32, 16, 8, 4, 2\}$: the empirical spectral densities of the two fully connected layers move continuously through the phases of [[Heavy-tailed self-regularization]], from Random-like at $b = 250$ and larger, through Bleeding-out at $b = 100$ and Bulk+Spikes at $b = 32$, to a shape consistent with Heavy-Tailed at $b = 2$, while the Stable Rank and the MP Soft Rank fall systematically as the batch size falls and the test accuracy rises over the range the experiment spans, with the source noting that test accuracy "actually increases for extremely small $b$, and then it gradually decreases as $b$ increases" (Figures 29 to 31 of the source). The source reads this as the generalization gap: smaller batches make the training process itself more strongly self-regularizing, and it is that regularization that improves the test accuracy.

```quote
At batch size $b=250$ (and larger), the ESD resembles a pure MP distribution with no outliers/spikes; it is Random-like. [...] Finally, at the smallest size, $b=2$, extra mass from the main part of the ESD plot almost touches the spike, and the curvature of the ESD changes, consistent with Heavy-Tailed.
```

## Method

The model is trained for an ensemble of ten runs at each batch size, with SGD and momentum 0.9, a learning rate of 0.01, early stopping on the total loss (which terminates at fewer than 100 epochs, Section 6 of the source), and batch normalization on the convolutional layers only; the weight matrices are saved at the end of every epoch and the spectral densities of the final weights of layers FC1 and FC2 are histogrammed and fitted, as in [[The weight matrices of trained networks have heavy-tailed eigenvalue spectra]]. The phase of each spectral density is read off its shape against the taxonomy of Table 7 of the source, and the ranks and accuracies are the ensemble means of Figure 29. The dataset, the algorithm, the architecture, the initialization and the absence of explicit regularization are conditions the source states.

## Remarks

- The result is one small network on one dataset. The source itself presents it as an exhibition of its taxonomy — "we can exhibit all 5 of the main phases of training by varying only the batch size" (Section 7) — not as a measurement on production models, and the batch sizes it varies stop at 2 and 500, well below the $10^3$ to $10^4$ where the generalization gap is usually studied.
- The reading of the phase order as a cause of the accuracy gain is the source's interpretation. The correlation between the phase of the spectrum and the test accuracy across batch sizes is the evidence for it; no mechanism is tested, and the same knob (batch size) changes the gradient noise, the number of steps and the effective learning rate at once.
- The MP Soft Rank and the Stable Rank fall together with the batch size (Figure 29), which is the quantitative form of "more self-regularization"; the fitted power-law exponent is not reported per batch size in the source, so the quantity this result measures is the phase of the spectrum, read visually, rather than a number.
