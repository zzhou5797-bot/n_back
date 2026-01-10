# Design Document: Phase 4 - 3D Spatial N-Back

## 1. Theoretical Concept
The 3D Spatial N-Back extends the spatial memory training from a 2D 3x3 grid (9 positions) to a 3D 3x3x3 cube (27 positions). The user must memorize the position of a stimulus in three-dimensional space.

### Stimuli Dimensions
1.  **3D Position (x, y, z)**: The core dimension. The target moves within a 3x3x3 cubic grid.
2.  **Audio/Letter**: Secondary dimension (Dual N-Back legacy).
3.  **Color**: Tertiary dimension (Triple N-Back legacy).
4.  (Optional) **Number**: Quaternary dimension.

For the purpose of "Phase 4 3x (3D Spatial)", we focus on **Position + Letter + Color**.

## 2. Visualization in Terminal (2D Screen)
Representing a 3D cube on a 2D terminal requires slicing or projection.

### Slicing Method (Selected)
We display the cube as three 3x3 grids side-by-side (or vertically stacked), representing the slices along the Z-axis (Depth).

-   **Slice 1 (Front/Top)**: z = 0
-   **Slice 2 (Middle)**: z = 1
-   **Slice 3 (Back/Bottom)**: z = 2

Layout:
```
      [ Front ]             [ Middle ]             [ Back ]
    ┏━━━━━━━━━━━┓         ┏━━━━━━━━━━━┓         ┏━━━━━━━━━━━┓
    ┃ .   .   . ┃         ┃ .   .   . ┃         ┃ .   .   . ┃
    ┃ .   A   . ┃         ┃ .   .   . ┃         ┃ .   .   . ┃
    ┃ .   .   . ┃         ┃ .   .   . ┃         ┃ .   .   . ┃
    ┗━━━━━━━━━━━┛         ┗━━━━━━━━━━━┛         ┗━━━━━━━━━━━┛
```
The active cell will be highlighted in one of these three grids.

## 3. Game Logic
-   **Grid Size**: 3 x 3 x 3 = 27 unique positions.
-   **Coordinates**: `(x, y, z)` where x, y, z ∈ {0, 1, 2}.
-   **Matching Condition**: A position match occurs if `current.x == target.x` AND `current.y == target.y` AND `current.z == target.z`.
-   **Input**:
    -   `p` (Position match)
    -   `l` (Letter match)
    -   `c` (Color match)

## 4. Implementation Details
-   **Struct**: `Spatial3DGame`
-   **Stimulus**: `SpatialStimulus { x, y, z, letter, color }`
-   **RNG**: Needs to generate x, y, z independently or a single index 0..26.
-   **UI**: `draw_3d_game` function in `ui.rs`.
    -   Accepts `x, y, z` instead of `pos`.
    -   Renders 3 grids.
    -   Highlights the cell at `(x, y)` in the grid corresponding to `z`.

## 5. Progression
-   Start at 2-Back.
-   Threshold 80% accuracy to advance.
-   This mode emphasizes spatial depth memory.
