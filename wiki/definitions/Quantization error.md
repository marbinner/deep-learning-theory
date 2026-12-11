---
type: definition
kind: quantity
summary: The difference between a tensor and its quantized version, entry by entry, which is the error that quantization adds to the values a network computes with.
source: "[[nagel2021white]]"
locator: "Section 3.3, Eq. (25)"
review: draft
---

The **quantization error** of a value $r$ with quantized version $\tilde r$ is

$$\Delta r := \tilde r - r.$$

For a tensor $V$ of real values whose entries are quantized by [[Uniform affine quantization|uniform affine quantization]] to the tensor $\tilde V$, the quantization error is the tensor of the same shape whose entry at each position is the error of that entry. The error of a layer is the error of its weight tensor, as in the source; where the activations are quantized they have an error of the same kind, which the source does not fold into one quantity for the layer. The scalar summary used by the source's mean squared error range setting is the squared Frobenius norm of the error tensor, the sum of the squared entries, which that setting minimizes.

```quote
Another common issue is that quantization error is often biased. This means that the expected output of the original and quantized layer or network is shifted ($\mathop{\mathbb{E}}\left[\mathbf{W}\mathbf{x}\right]\neq\mathop{\mathbb{E}}\left[\mathbf{\widehat{W}}\mathbf{x}\right]$). This kind of error is more pronounced in depth-wise separable layers with only a few elements per output channel (usually 9 for a $3\times3$ kernel). The main contributor to this error is often the clipping error, as a few strongly clipped outliers will likely lead to a shift in the expected distribution. [...] For a quantized layer $\mathbf{\widehat{W}}$ with quantization error $\mathrm{\Delta}\mathbf{W}=\mathbf{\widehat{W}}-\mathbf{W}$.
```

> [!notation]
> - $r$ — a real value before quantization.
> - $\tilde r$ — the value a quantizer assigns to $r$: its quantized version, after de-quantization.
> - $\Delta r$ — the quantization error of one value $r$: the stored value minus the value before quantization.
> - $V$ — a tensor of real values before quantization: the weights or the activations of a layer.
> - $\tilde V$ — the quantized version of $V$: the values that are stored after de-quantization.

## Remarks

- The error is signed: it is the stored value minus the original, not its absolute value. A negative entry means that the quantizer rounded down.
- The source uses the same symbol, `\Delta\mathbf{W}`, for the error of a weight tensor, and notes that the error is often biased: the expected output of a quantized linear layer is shifted by the error of its weights times the mean input, which a bias correction can absorb.
- The quantization error is not the same as the change in the loss or the accuracy of the network. A small error on every weight can leave the output unchanged, and a large error on a few weights that the output depends on can change it a great deal.
