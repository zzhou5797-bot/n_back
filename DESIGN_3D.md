# Design Document: Phase 4 - 3D Spatial N-Back (Cube Mode)

## 1. Theoretical Concept
The 3D Spatial N-Back extends the spatial memory training from a 2D 3x3 grid (9 positions) to a 3D 3x3x3 cube (27 positions). The user must memorize the position of a stimulus in three-dimensional space.

### Stimuli Dimensions
1.  **3D Position (x, y, z)**: The core dimension. The target moves within a 3x3x3 cubic grid.
2.  **Audio/Letter**: Secondary dimension.
3.  **Color**: Tertiary dimension.

## 2. Visualization in Terminal (Rotatable Cube)
To better represent 3D space, we use a **3D Projection** method rather than 2D slicing.

-   **Wireframe Cube**: We render 27 points representing the nodes of the 3x3x3 grid.
-   **Perspective**: A simple weak-perspective or orthographic projection is used to map 3D coordinates (x,y,z) to 2D terminal coordinates (col, row).
-   **Interactivity**: The user can rotate the cube freely using arrow keys (Yaw and Pitch rotation) to understand the depth and position of the active stimulus.
-   **Transparency**: All nodes are visible ("transparent"), allowing the user to see stimuli deep inside the cube structure.

## 3. Game Logic
-   **Grid Size**: 3 x 3 x 3 = 27 unique positions.
-   **Matching**: `(x, y, z)` must match exactly.
-   **Input**:
    -   `p` (Position match)
    -   `l` (Letter match)
    -   `c` (Color match)
    -   **Arrow Keys**: Rotate the view.

## 4. Implementation Details
-   **Engine**: `src/render_3d.rs` handles the 3D math (rotation matrices) and rendering using `crossterm`.
-   **Loop**: The game runs in a raw-mode event loop to process rotation inputs in real-time while waiting for the next stimulus timer.
