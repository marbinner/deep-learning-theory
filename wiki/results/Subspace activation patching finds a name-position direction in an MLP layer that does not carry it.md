---
type: result
summary: In GPT-2 small, distributed alignment search finds a 1-dimensional subspace in the layer-8 MLP that shifts the name-position signal, although patching the whole layer moves it the other way.
rigor: empirical
provenance: published
source: "[[makelov2023subspace]]"
locator: "Section 4.4, Table 1"
assumes: ["[[Indirect object identification task]]", "[[Causal language modeling on natural text]]"]
unreported: [initialization, algorithm]
architectures: ["[[Transformers]]"]
shows: ["[[Interpretability illusions]]"]
review: draft
---

On the [[Indirect object identification task]] in GPT-2 small, distributed alignment search finds a 1-dimensional subspace of the layer-8 MLP's post-activation whose activation patch flips the name-position signal: patching along it from a sentence of one name order into a sentence of the other reduces the mean logit difference between the two names by 46.7% of its value, while patching the whole MLP layer changes it by −8%, that is, in the opposite direction. A substantial part of the subspace lies in the kernel of the MLP's output projection — the paper reports norms of about 0.65 and 0.75 for its kernel and row-space parts — and when the kernel part is removed the effect falls to 13.5%. Patching along the same 1-dimensional subspace found in the residual stream at the same layer gives 140.7%, and removing its kernel part leaves 127.5%, so the residual-stream direction does not depend on a part that cannot reach the output. The paper reads the MLP finding as a subspace that appears to carry name position in a component that does not carry it.

```quote
While patching the $\mathbf{v}_{\text{MLP}}$ direction has a significant effect on the FLDD metric ($46.7\%$), this effect is greatly diminished when we remove the component of $\mathbf{v}_{\text{MLP}}$ in $\ker W_{out}$ whose activations are (provably) causally disconnected from model predictions ($13.5\%$), or when we patch the entire MLP activation ($-8\%$, actually increasing confidence). By contrast, performing analogous ablations on $\mathbf{v}_{\text{resid}}$ leads to roughly the same numbers for the three analogous interventions ($140.7\%/127.5\%/123.6\%$; we refer the reader to Section 5 for details on the $\mathbf{v}_{\text{resid}}$ experiments).
```

## Method

The task is the one of [[wang2022interpretability]]: sentences of the form "When Mary and John went to the store, John gave a bottle of milk to", where the model should predict the name that is not the repeated subject. The metric is the fractional logit difference decrease: the drop in the logit difference between the indirect object and the subject, divided by the logit difference of the unpatched model, averaged over the test set; 0% means no change and values above 100% mean the patch more often than not flips the preferred name. Every patch is between two sentences that differ only in the order of the two names. Distributed alignment search optimizes the subspace so that a patch between sentences whose two names are in the same order maximizes the logit difference between the indirect object and the subject, and a patch between sentences whose order is switched minimizes it; it is trained on one set of sentences and evaluated on a held-out set with different names, objects and templates. The layer-8 MLP has a down-projection $W_{\text{out}}\in\mathbb{R}^{768\times 3072}$, so its kernel takes at least 2304 of the 3072 dimensions of the post-activation; the subspace is split into its projections on the kernel and on the row space, and each is patched on its own. The paper reports the same effect for 100-dimensional subspaces.

## Remarks

The paper's own test for the illusion presupposes that the patched component is an MLP layer with a down-projection, so it is a test for this kind of component. It defends against overfitting by the held-out set and reports that overfitting is a real concern when the training set has few names. The result is one task in one model; the paper argues rather than measures that the mechanism is common.

This note follows the paper's notation `v_MLP` for the subspace found in the MLP and `v_resid` for the one found in the residual stream. The statement quotes percentages as the source reports them, including the negative one for the whole-layer patch.
