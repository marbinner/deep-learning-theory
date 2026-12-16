---
type: result
summary: On modular addition modulo 97, the spectral energy of the training loss over the first 400 updates has a pattern similar to validation accuracy at 10,000 steps, and is proposed as an indicator that grokking will occur.
rigor: empirical
provenance: published
source: "[[notsawo2023grokking]]"
locator: "Abstract; Section 3, Figure 2; Appendices A.2–A.4"
assumes: ["[[Modular addition task]]", "[[AdamW]]", "[[Weight decay (definition)]]", "[[Cross-entropy loss]]", "[[Full-batch training]]"]
models: ["[[Modular arithmetic tasks]]"]
architectures: ["[[Transformers]]"]
unreported: [initialization, regime]
shows: ["[[Grokking]]"]
about: ["[[Grokking]]"]
review: draft
---

> [!notation]
> - $r$ — the training fraction $|\mathcal{D}_{train}|/|\mathcal{D}|$; for the symmetric modular-addition task the source defines $|\mathcal{D}|=p(p+1)/2$, not $p^2$.
> - $t_2$ — the step at which training accuracy first reaches 100%.
> - $t_4$ — the step at which validation accuracy first reaches 100%.
> - $a$, $c$, $\gamma$ — the constants of the fitted power law $t_4(r)=ar^{-\gamma}+c$; the source writes the constant term `b`.

On the [[Modular addition task|modular addition task modulo 97]] with a two-layer transformer of embedding width 128 and four attention heads, trained by [[AdamW]] with learning rate $10^{-4}$, [[Weight decay (definition)|weight decay]] 1, full-batch updates and a [[Cross-entropy loss|cross-entropy loss]], the source reports that the spectral energy (Hjorth activity) of the training loss over the first 400 updates has a pattern similar to the validation accuracy after 10,000 updates across a grid of learning rates and weight decays. For $r=0.5$ it gives this comparison in Figure 2, and it proposes the spectral signature of the early loss curve as a low-cost indicator of whether grokking will occur. The claim is about the occurrence of later generalization, not about the length of the delay $t_4-t_2$, which the source does not predict.

```quote
In this paper, we propose a low-cost method to predict grokking without training for a large number of epochs. In essence, by studying the learning curve of the first few epochs, we show that one can predict whether grokking will occur later on. [...] We propose using the spectral signature of a learning curve derived by applying the Fourier transform to quantify the amplitude of low-frequency components to detect the presence of such oscillations. [...] Figure 2: The first figure (top) represents the validation accuracy (%) at the end of the training ($10k$ steps), and the second figure (bottom) represents the spectral energy (activity) in the training loss for the first 400 training steps ($r=0.5$). On the x-axis we have the weight decay strength, and on the y-axis we have the learning rate. A similarity is observed between the oscillation patterns in the training loss during the initial stages of training and the validation accuracy. This suggests that the spectral signature can be used as an indicator or proxy for the upcoming grokking phenomenon.
```

## Method

The transformer has two layers, embedding width 128 and four attention heads, about $4\times10^{5}$ non-embedding parameters. Training uses AdamW with learning rate $10^{-4}$, weight decay 1, $\beta_1=0.9$, $\beta_2=0.98$, linear warmup over the first 10 updates and minibatch size equal to the training set. The task is modular addition modulo 97, with pairs split into training and validation sets; the source also reports permutation composition in $S_5$ in the Appendix.

The spectral signature is computed from the training loss curve after removing its non-oscillatory components by a low-pass filter; the activity is the zeroth spectral moment of the power spectrum, the integral over frequency of the squared magnitude of the Fourier transform of the filtered loss, which equals the integral of the squared filtered loss over training time by Parseval's theorem (the signal power, or variance when the filtered loss is centred); the source writes the moment as `m_0(L)`. The source plots validation accuracy after 10,000 updates against the activity over the first 400 updates across learning rates and weight decays, and also reports the comparison for other training fractions in Figures 8 and 9.

To classify runs as grokking or non-grokking, the source fits $t_4(r)=ar^{-\gamma}+c$ on runs it knows to grok at each training fraction $r$ and stops a run if it has not generalized after $t_4(r)+1000$ steps. The appendix reports $(\gamma,a,b)=(7.73,1.09\times10^{15},1442.63)$ for modular addition and $(1.18,1.85\times10^{6},0)$ for $S_5$ over $r\ge r_{\min}$.

## Remarks

- The first 400 updates are not guaranteed to lie before interpolation: in Figure 1 the training accuracy is close to perfect by $t_2<300$, while validation accuracy reaches its level near $t_4\approx 7{,}000$. The signal is therefore an early-training proxy for occurrence, not a measurement restricted to the pre-interpolation phase.
- The stopping rule for non-grokking is an empirical convention; the authors say that failing to generalize by $t_4(r)+1000$ does not imply that no grokking would occur later.
- The paper also reports that the loss landscape along one- and two-dimensional slices is irregular and that the trajectory lies mostly in a low-dimensional subspace, but those observations are not used to make a delay prediction.
