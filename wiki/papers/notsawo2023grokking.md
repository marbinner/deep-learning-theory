---
type: paper
title: "Predicting Grokking Long Before it Happens: A look into the loss landscape of models which grok"
authors: [Pascal Jr. Tikeng Notsawo, Hattie Zhou, Mohammad Pezeshki, Irina Rish, Guillaume Dumas]
year: 2023
venue: "arXiv preprint"
arxiv: "2306.13253"
summary: Proposes the spectral energy of early loss oscillations as an indicator of whether grokking will occur later, without predicting the delay, and examines the loss landscape.
review: draft
---

## What it shows

> [!notation]
> - $r$ — the training fraction.
> - $a$, $c$, $\gamma$ — the constants of the fitted power law $t_4(r)=ar^{-\gamma}+c$; the source writes the constant term `b`.

- Trains two-layer, four-head transformers with embedding width 128 on modular addition modulo 97 and permutation composition in $S_5$, mostly with AdamW at learning rate $10^{-4}$, weight decay 1 and full-batch updates, and defines grokking by the step $t_4$ at which validation accuracy reaches 100% after training accuracy reaches 100% at $t_2$ (Sections 2.2–2.3).
- Proposes the spectral signature of the training-loss curve, such as its spectral energy or Hjorth activity, and reports that the activity over the first 400 training steps has a similar pattern to validation accuracy at 10,000 steps across grids of learning rate and weight decay (Section 3 and Figures 2, 8 and 9).
- Defines non-grokking operationally with a power law $t_4(r)=ar^{-\gamma}+c$ fitted on known grokking hyperparameters at each training fraction $r$, stopping training at $t_4(r)+1000$ steps without generalization, and reports fits for modular addition and $S_5$ (Appendices A.2–A.3).
- Reports that the training and validation curves oscillate, and studies one- and two-dimensional loss-landscape slices and Hessian spectra along the trajectory (Section 4 and Appendix B).

## Limits

The paper predicts whether grokking will occur, not how long the delay is. Its spectral measurement is over the first 400 training steps rather than guaranteed before interpolation: in its Figure 1 the training accuracy is close to perfect by $t_2<300$ steps even though validation generalizes near $t_4\approx 7{,}000$. Its label of a run as non-grokking is an empirical stopping rule and the authors state that it does not imply no later generalization. The spectral relation is shown across hyperparameter grids rather than as a calibrated predictor for a new task.
