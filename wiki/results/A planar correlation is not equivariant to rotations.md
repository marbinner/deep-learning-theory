---
type: result
kind: proposition
summary: Rotating the input of a planar correlation is the same as correlating and then rotating only when the filter is rotated back, so with a fixed filter a planar correlation is not equivariant to rotations.
rigor: proved
provenance: published
source: "[[cohen2016group]]"
locator: "Eq. (9), Section 5"
assumes: ["[[Group convolutional network (definition)]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
architectures: ["[[Equivariant networks]]"]
review: draft
---

Let $\Phi$ be an image with $c$ channels and $\psi$ a filter, both feature maps on the plane, and let the planar correlation be
$$(\Phi \star \psi)(z) = \sum_{z'} \sum_{k=1}^{c} \Phi_k(z')\,\psi_k(z'-z),$$
where $z'$ runs over the points of the plane; this is the group convolution of [[Group convolutional network (definition)]] for the translation group. Let $T_r$ be the rotation by $r$ acting on images, $(T_r\Phi)(z) = \Phi(r^{-1}z)$. Then
$$(T_r\Phi) \star \psi = T_r\bigl(\Phi \star (T_{r^{-1}}\psi)\bigr).$$
Hence, for a filter that is not itself invariant under the rotation, the correlation does not commute with it: the correlation of a rotated image is the rotation of the correlation with the inverse-rotated filter. A planar correlation is equivariant to translations but not to rotations.

```quote
Although convolutions are equivariant to translation, they are not equivariant to other isometries of the sampling lattice. For instance, as shown in the supplementary material, rotating the image and then convolving with a fixed filter is not the same as first convolving and then rotating the result: $\displaystyle[[L_{r}f]\star\psi](x)=L_{r}[f\star[L_{r^{-1}}\psi]](x)$ (9) In words, this says that the correlation of a rotated image $L_{r}f$ with a filter $\psi$ is the same as the rotation by $r$ of the original image $f$ convolved with the inverse-rotated filter $L_{r^{-1}}\psi$.
```

> [!notation]
> - $r$ — a rotation of the plane, an element of the group of rotations by multiples of a right angle.
> - $T_r$ — the action of the group element on feature maps: it moves the value at one point of the index set to another.
> - $\psi$ — a filter: a function on the plane with as many channels as the image.
> - $z$ — a point of the index set of a layer, at which a feature map is evaluated.
> - $c$ — the number of channels of the image and of the filter.

## Proof

The identity is Eq. (9) of [[cohen2016group]], derived in Appendix A of the source by substituting the rotation into the correlation and moving it from the image to the filter. The same computation with a translation in place of the rotation gives Eq. (8) of the source.

## Remarks

- The result is a computation for one layer with one filter. It does not say that a trained convolutional network with several filters is not equivariant: if the network learns rotated copies of the same filter, the stack of feature maps is equivariant although the individual maps are not, as the source notes after Eq. (9).
- The source's symbol for the action of a group element is `L`, written `L_r` for a rotation; it is written $T_r$ here, because $L$ is the depth in this wiki.
- The paper's rotation $r$ is an element of a finite group of rotations of the square grid; the statement is about those rotations and not about an arbitrary rotation of the plane.
