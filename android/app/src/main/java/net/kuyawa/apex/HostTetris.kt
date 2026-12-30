package net.kuyawa.apex

import android.os.SystemClock
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue

const val TETRIS_WIDTH = 10
const val TETRIS_HEIGHT = 20

enum class Tetromino(val value: Int) {
    I(1), O(2), T(3), S(4), Z(5), J(6), L(7);

    fun cells(rotation: Int): List<Pair<Int, Int>> {
        val base = SHAPES[ordinal].toMutableList()
        if (this == O) return List(4) { base[it * 2] to base[it * 2 + 1] }
        val side = if (this == I) 3 else 2
        var x = 0
        var y = 0
        fun rotate() {
            val oldX = x
            val oldY = y
            x = side - oldY
            y = oldX
        }
        // SHAPES is flattened x,y,x,y...; rotate each pair in place.
        for (step in 0 until (rotation % 4 + 4) % 4) {
            for (index in 0 until 4) {
                x = base[index * 2]
                y = base[index * 2 + 1]
                rotate()
                base[index * 2] = x
                base[index * 2 + 1] = y
            }
        }
        return List(4) { base[it * 2] to base[it * 2 + 1] }
    }

    companion object {
        private val SHAPES = arrayOf(
            intArrayOf(0, 1, 1, 1, 2, 1, 3, 1),
            intArrayOf(0, 0, 1, 0, 0, 1, 1, 1),
            intArrayOf(1, 0, 0, 1, 1, 1, 2, 1),
            intArrayOf(1, 0, 2, 0, 0, 1, 1, 1),
            intArrayOf(0, 0, 1, 0, 1, 1, 2, 1),
            intArrayOf(0, 0, 0, 1, 1, 1, 2, 1),
            intArrayOf(2, 0, 0, 1, 1, 1, 2, 1),
        )
    }
}

enum class TetrisState { READY, PLAYING, PAUSED, GAME_OVER }
enum class TetrisAction { LEFT, RIGHT, ROTATE, SOFT_DROP, HARD_DROP, PAUSE, PRIMARY, RESTART }

fun tetrisTapAction(column: Int, row: Int): TetrisAction =
    if (row >= TETRIS_HEIGHT - 2) TetrisAction.HARD_DROP
    else if (column < 2) TetrisAction.LEFT
    else if (column >= TETRIS_WIDTH - 2) TetrisAction.RIGHT
    else TetrisAction.ROTATE

class TetrisGame(seed: Long) {
    var board: Array<IntArray> = Array(TETRIS_HEIGHT) { IntArray(TETRIS_WIDTH) }
        private set
    var piece: Tetromino? = null
        private set
    var rotation: Int = 0
        private set
    var px: Int = 3
        private set
    var py: Int = 0
        private set
    var score: Long = 0L
        private set
    var lines: Int = 0
        private set
    var level: Int = 1
        private set
    var state: TetrisState = TetrisState.READY
        private set
    var helpOpen: Boolean = false
    private var rng: Long = if (seed == 0L) 0x9E3779B97F4A7C15uL.toLong() else seed
    private var dropElapsedMs: Double = 0.0

    private fun nextPiece(): Tetromino {
        rng = rng xor (rng shl 13)
        rng = rng xor (rng ushr 7)
        rng = rng xor (rng shl 17)
        return Tetromino.entries[((rng ushr 1) % 7).toInt()]
    }

    fun start() {
        board = Array(TETRIS_HEIGHT) { IntArray(TETRIS_WIDTH) }
        piece = null
        rotation = 0
        px = 3
        py = 0
        score = 0L
        lines = 0
        level = 1
        state = TetrisState.PLAYING
        helpOpen = false
        dropElapsedMs = 0.0
        spawn()
    }

    private fun spawn() {
        piece = nextPiece()
        rotation = 0
        px = 3
        py = 0
        dropElapsedMs = 0.0
        if (collides(rotation, px, py)) {
            piece = null
            state = TetrisState.GAME_OVER
        }
    }

    fun collides(rotation: Int, px: Int, py: Int): Boolean {
        val current = piece ?: return false
        for ((dx, dy) in current.cells(rotation)) {
            val x = px + dx
            val y = py + dy
            if (x < 0 || x >= TETRIS_WIDTH || y >= TETRIS_HEIGHT) return true
            if (y >= 0 && board[y][x] != 0) return true
        }
        return false
    }

    fun activeCells(): List<Triple<Int, Int, Int>> {
        val current = piece ?: return emptyList()
        return current.cells(rotation).map { (dx, dy) -> Triple(px + dx, py + dy, current.value) }
    }

    fun ghostY(): Int? {
        piece ?: return null
        var y = py
        while (!collides(rotation, px, y + 1)) y++
        return y
    }

    internal fun placeForTest(piece: Tetromino, rotation: Int, x: Int, y: Int) {
        this.piece = piece
        this.rotation = rotation
        px = x
        py = y
    }

    internal fun lockForTest() = lockPiece()

    private fun lockPiece() {
        val current = piece ?: return
        for ((dx, dy) in current.cells(rotation)) {
            val x = px + dx
            val y = py + dy
            if (y in 0 until TETRIS_HEIGHT && x in 0 until TETRIS_WIDTH) board[y][x] = current.value
        }
        var cleared = 0
        for (row in board) if (row.all { it != 0 }) cleared++
        if (cleared > 0) {
            val next = Array(TETRIS_HEIGHT) { IntArray(TETRIS_WIDTH) }
            var write = TETRIS_HEIGHT
            for (y in TETRIS_HEIGHT - 1 downTo 0) {
                if (board[y].all { it != 0 }) continue
                write--
                next[write] = board[y]
            }
            board = next
            lines += cleared
            level = 1 + lines / 10
            score += when (cleared) { 1 -> 100L; 2 -> 300L; 3 -> 500L; else -> 800L } * level
        }
        piece = null
        dropElapsedMs = 0.0
        spawn()
    }

    private fun down(awardSoftDrop: Boolean): Boolean {
        if (collides(rotation, px, py + 1)) {
            lockPiece()
            return false
        }
        py += 1
        if (awardSoftDrop) score += 1
        return true
    }

    private fun dropIntervalMs(): Double = (700 - (level - 1).coerceAtMost(20) * 45).coerceAtLeast(100).toDouble()

    fun tick(dtMs: Double): Boolean {
        if (state != TetrisState.PLAYING || helpOpen) return false
        var changed = false
        dropElapsedMs += dtMs.coerceAtLeast(0.0)
        while (state == TetrisState.PLAYING && dropElapsedMs >= dropIntervalMs()) {
            dropElapsedMs -= dropIntervalMs()
            down(false)
            changed = true
        }
        return changed
    }

    fun input(action: TetrisAction) {
        if (helpOpen) return
        when (action) {
            TetrisAction.RESTART -> start()
            TetrisAction.PRIMARY -> when (state) {
                TetrisState.READY, TetrisState.GAME_OVER -> start()
                TetrisState.PAUSED -> state = TetrisState.PLAYING
                TetrisState.PLAYING -> {}
            }
            TetrisAction.PAUSE -> when (state) {
                TetrisState.PLAYING -> state = TetrisState.PAUSED
                TetrisState.PAUSED -> state = TetrisState.PLAYING
                else -> {}
            }
            else -> {
                if (state != TetrisState.PLAYING) return
                when (action) {
                    TetrisAction.LEFT -> if (!collides(rotation, px - 1, py)) px -= 1
                    TetrisAction.RIGHT -> if (!collides(rotation, px + 1, py)) px += 1
                    TetrisAction.ROTATE -> rotate()
                    TetrisAction.SOFT_DROP -> { down(true); dropElapsedMs = 0.0 }
                    TetrisAction.HARD_DROP -> {
                        var distance = 0L
                        while (!collides(rotation, px, py + 1)) { py++; distance++ }
                        score += distance * 2
                        lockPiece()
                    }
                    else -> {}
                }
            }
        }
    }

    private fun rotate() {
        val next = (rotation + 1) % 4
        val kicks = listOf(0 to 0, -1 to 0, 1 to 0, 0 to -1, -2 to 0, 2 to 0, -1 to -1, 1 to -1)
        for ((dx, dy) in kicks) {
            if (!collides(next, px + dx, py + dy)) {
                rotation = next
                px += dx
                py += dy
                return
            }
        }
    }
}

object HostTetris {
    var version by mutableStateOf(0)
        private set
    var game: TetrisGame = TetrisGame(SystemClock.elapsedRealtime() xor 0x5EED5EEDL)
        private set
    private var lastTickMs = SystemClock.elapsedRealtime()

    fun reset() {
        game = TetrisGame(SystemClock.elapsedRealtime() xor 0x5EED5EEDL)
        lastTickMs = SystemClock.elapsedRealtime()
        version++
    }

    fun act(action: TetrisAction) {
        game.input(action)
        version++
    }

    fun setHelp(open: Boolean) {
        game.helpOpen = open
        version++
    }

    fun tick() {
        val now = SystemClock.elapsedRealtime()
        val dt = (now - lastTickMs).coerceIn(0L, 100L).toDouble()
        lastTickMs = now
        if (game.tick(dt)) version++
    }
}
