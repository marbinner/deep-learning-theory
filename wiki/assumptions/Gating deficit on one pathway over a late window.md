---
type: assumption
summary: "One pathway of a multi-pathway network receives no gradient updates over a window of epochs that starts after the features have been learned, so its weights stay at their values at the start of the window."
axis: trajectory
source: "[[kleinman2024critical]]"
locator: "Section 3.3 and Figure 2"
models: ["[[Deep linear network]]"]
review: draft
---

In a network with several pathways from the input to the output, a **late gating deficit** to one pathway over a window $[t_{\mathrm{start}}, t_{\mathrm{end}}]$ of epochs is the training in which no gradient update is applied to the weights of that pathway during the window — its parameters stay at their values at the start of the window while the other pathways train — and the window starts after the features have been learned: every singular mode has already grown in the run without a deficit. The source withholds the gradient from the deprived pathway — the PyTorch `.detach()` method applied on its output during the window, the total output still the sum of both pathways' contributions — and shifts the desired target by the baseline of the deprived pathway's output, so that the training pathway learns only the unexplained component of the output and not the entire output.

```quote
In the multi-pathway experiments, when we applied the deficit to a pathway, which we refer to as “blocking” or “gating” an input to a pathway in the paper, the desired target output was also shifted by a baseline amount corresponding the deprived pathway’s output. This was to ensure that the normal pathway was only required to learn the unexplained component of the output, and not the entire output. [...] In particular, this deficit corresponds to a deficit where the gradient was not supplied to the deprived pathway during the deficit window.
[...]
Further, only gating deficits early during training affect how features get learned; gating deficits applied late in training do not alter the features that get learned by each pathway (Fig. 1, bottom row).
```

> [!notation]
> - $t_{\mathrm{start}}$, $t_{\mathrm{end}}$ — the epochs at which the late gating deficit starts and ends. In the source the two settings differ: the SGD runs of Figure 2 use a fixed-length deficit of 150 epochs starting at epochs $\{0, 400, 750\}$ (early, middle and late), so the late window is epochs 750 to 900; the integration of Eq. 7 runs for 1000 epochs with an early window of the first 15 epochs and a late window of epochs 100 to 115.

## Remarks

- This is the [[Early gating deficit on one pathway|early gating deficit]] of the same source with the window moved after the features are learned; what the two have in common is the withholding of the gradient, and what differs is where the window falls relative to the learning of the singular modes.
- The source reports the late deficit in the simulations of Section 3.3 (Figure 2, right) and in the integrated equations of Section 3.2 (Figure 1, bottom row); it states no theorem about it.