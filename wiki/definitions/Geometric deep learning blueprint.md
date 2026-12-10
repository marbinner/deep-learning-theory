---
type: definition
kind: procedure
axis: architecture
summary: A procedure for building an architecture from a local equivariant map, a global invariant map and a coarsening operator, given a domain with a symmetry group.
source: "[[bronstein2021geometric]]"
locator: "Section 3.5"
review: draft
---

Let $G$ be a group of symmetries of the domain on which the inputs are signals, and suppose that the domain carries a metric. The **Geometric Deep Learning blueprint** builds an architecture from three kinds of map:

- a local $G$-equivariant map, whose value at a point $z$ depends on the signal only through its values in a neighbourhood of $z$;
- a global $G$-invariant map, such as the average over the group;
- a coarsening operator $P$, which maps a signal on the domain to a signal on a coarser domain.

A network is a composition of local equivariant maps, separated by pointwise nonlinearities, with coarsening operators between them and a global invariant map at the output; each composition increases the receptive field of a layer while preserving the stability properties of the local equivariant maps.

```quote
In summary, the geometry of the input domain, with knowledge of an underyling symmetry group, provides three key building blocks: (i) a local equivariant map, (ii) a global invariant map, and (iii) a coarsening operator. These building blocks provide a rich function approximation space with prescribed invariance and stability properties by combining them together in a scheme we refer to as the
Geometric Deep Learning Blueprint (Figure 8).
```

> [!notation]
> - $G$ — the group whose action is respected.
> - $z$ — a point of the index set of a layer, at which a feature map is evaluated.
> - $P$ — a coarsening operator: it maps a signal on the domain to a signal on a coarser domain.

## Remarks

- The blueprint fixes no particular group, domain or implementation: the source says that different geometric deep learning methods differ in their choice of the domain, the symmetry group and the implementation of the three building blocks (Section 3.5).
- The source writes the domain as `\Omega`, a symbol this wiki uses for the order of growth, so the domain is left unnamed here.
- The blueprint is a design principle and not a theorem: the source presents it as a scheme that the architectures it studies are instances of, and says that the geometric priors it collects are necessary conditions rather than a prescription of one architecture (Section 3.5).
- The global invariant map is what makes the output invariant; without it the composition is equivariant at every layer, which is the form a segmentation or a node-wise prediction needs.
