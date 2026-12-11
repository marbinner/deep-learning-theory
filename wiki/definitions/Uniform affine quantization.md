---
type: definition
kind: object
summary: A quantization scheme that maps each real value to one of a power-of-two number of equally spaced levels, fixed by a scale, a zero-point and a bit-width.
axis: architecture
source: "[[nagel2021white]]"
locator: "Section 2.2, Eq. (4) to (7)"
review: draft
---

**Uniform affine quantization** is a quantization scheme that replaces a real value $r$ by one of $2^{\kappa}$ equally spaced levels. It is fixed by a scale $s>0$, a zero-point $z$ and a bit-width $\kappa$, and the quantizer returns

$$\tilde r = Q(r; s, z, \kappa) = s\left(\min\left(\max\left(\lfloor r/s \rceil + z,\, 0\right),\, 2^{\kappa}-1\right) - z\right),$$

where $\lfloor \cdot \rceil$ rounds to the nearest integer and the two bounds truncate the integer to the interval $[0, 2^\kappa - 1]$. The scale is the step between neighbouring levels, the zero-point is the integer that represents the real value $0$, and the representable values are those between $-sz$ and $s(2^\kappa - 1 - z)$; a value outside that range is stored at the nearest end of it. Applying the quantizer to each entry of a tensor gives its quantized version, and the same parameters are used for every entry of the tensor unless the quantizer is applied channel by channel.

```quote
Uniform affine quantization, also known as asymmetric quantization, is defined by three quantization parameters: the scale factor $s$, the zero-point $z$ and the bit-width $b$. The scale factor and the zero-point are used to to map a floating point value to the integer grid, whose size depends on the bit-width. The scale factor is commonly represented as a floating-point number and specifies the step-size of the quantizer. The zero-point is an integer that ensures that real zero is quantized without error. This is important to ensure that common operations like zero padding or ReLU do not induce quantization error.
```

> [!notation]
> - $r$ — a real value before quantization.
> - $\tilde r$ — the value a quantizer assigns to $r$: its quantized version, after de-quantization.
> - $s$ — the scale of a uniform quantizer: the step between two neighbouring levels.
> - $z$ — the zero-point of a uniform quantizer: the integer that represents the real value $0$.
> - $\kappa$ — the bit-width of a quantizer: the number of bits in which each value is stored.
> - $Q$ — the quantization function, which maps a real value and the three parameters to a representable value.
> - $q$ — the integer that a uniform quantizer stores for a value: the entry of the integer grid from which the de-quantized value is recovered.

## Remarks

- The source writes the bit-width as `b`; here it is $\kappa$, because $b$ is the bias vector in this wiki's notation. The source writes the quantized value as `\widehat{\mathbf{x}}` and its integer representation as `\mathbf{x}_{\text{int}}`; here the quantized value of $r$ is $\tilde r$.
- The source's quantizer is uniform and affine: the levels are equally spaced, and the map from the integers to the reals is affine, $r = s(q - z)$ for an integer `q`. It is asymmetric unless $z = 0$, the case the source calls symmetric quantization.
- The scheme fixes one set of parameters for a whole tensor. The source calls finer choices per-channel quantization when a weight tensor has a separate quantizer for each output channel, and says it improves accuracy when the ranges of the channels differ.
