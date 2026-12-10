---
type: result
summary: In a two-pathway deep linear network, a gating deficit to one pathway applied after the features are learned leaves every feature learned by both pathways, exactly as in the run without a deficit.
rigor: heuristic
provenance: published
source: "[[kleinman2024critical]]"
locator: "Section 3.2 and Figures 1 and 2"
assumes: ["[[Deep multi-pathway linear network]]", "[[Squared loss]]", "[[Gradient flow (definition)]]", "[[Small initialization of the weights]]", "[[Targets are a linear map of the inputs]]", "[[Whitened inputs]]", "[[Early gating deficit on one pathway]]"]
shows: []
quantity: []
uses: ["[[Early epochs decide the learned features in a deep linear network]]"]
models: ["[[Deep linear network]]"]
architectures: []
review: draft
---

Consider a [[Deep multi-pathway linear network]] with two pathways, trained on the [[Squared loss|squared loss]] on targets that are a linear map of the inputs ([[Targets are a linear map of the inputs]]) with whitened inputs ([[Whitened inputs]]) and a [[Small initialization of the weights|small initialization]], and impose a [[Early gating deficit on one pathway|gating deficit]] to one pathway over a window $[t_{\mathrm{start}}, t_{\mathrm{end}}]$ of epochs that starts after the features have been learned. Then the features are learned equally by both pathways, as in the run without a deficit: the deficit leaves the learned representation unchanged. In the simulations of the source, a late deficit over epochs 750 to 900 of a 1000-epoch run leaves every singular value learned by both pathways (Figure 2, right), and in the integrated equations a late window over epochs 100 to 115 of a run of 1000 epochs leaves the final solution unchanged, with neither pathway dominating on average (Figure 1, bottom row). A deficit applied in the middle of training, before every mode is learned, affects only the modes that were not yet learned.

```quote
Further, only gating deficits early during training affect how features get learned; gating deficits applied late in training do not alter the features that get learned by each pathway (Fig. 1, bottom row).
```

## Derivation

The scalar equations of [[Early epochs decide the learned features in a deep linear network]] govern each singular mode of the two pathways, and a feature is learned when its mode has grown. A gating deficit freezes one pathway's equations over the window; if every mode has already grown by $t_{\mathrm{start}}$, freezing changes nothing that is left to grow, and the equations resume at the point they would have reached anyway, so the split of each mode between the pathways stays the one it would have been. If the window falls before some mode is learned, that mode's growth in the deprived pathway is delayed and the other pathway takes it. This is the source's account of why only the early window matters, and its integrated equations reproduce it.

> [!notation]
> - $t_{\mathrm{start}}$, $t_{\mathrm{end}}$ — the epochs at which the late gating deficit starts and ends: the deficit runs over the epochs from $t_{\mathrm{start}}$ to $t_{\mathrm{end}}$, after the features have been learned.

## Remarks

- This is the complement of [[Early epochs decide the learned features in a deep linear network]]: the same deficit, applied late, has no effect, which is what makes the sensitivity of the early window a critical period rather than a general fragility.
- Like the result it complements, this one is exact in the continuous-time limit on the infinite-sample loss and numerical on the finite-sample runs; the source states no theorem about it.