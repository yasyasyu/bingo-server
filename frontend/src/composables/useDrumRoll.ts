import { ref } from 'vue'
import { getAudioContext } from './audioContext'

const DRUM_URL = '/drumroll.mp3'
const TIMPANI_URL = '/timpaniroll.mp3'
const CYMBAL_URL = '/cymbal.mp3'

// 読み込んだ音声はアプリ全体で使い回す
const cache = new Map<string, AudioBuffer>()

async function loadBuffer(url: string): Promise<AudioBuffer | null> {
    const cached = cache.get(url)
    if (cached) return cached
    try {
        const res = await fetch(url)
        const buf = await getAudioContext().decodeAudioData(await res.arrayBuffer())
        cache.set(url, buf)
        return buf
    } catch (e) {
        console.error(`Failed to load ${url}`, e)
        return null
    }
}

export function useDrumRoll() {
    const audioContext = ref<AudioContext | null>(null)
    const drumBuffer = ref<AudioBuffer | null>(null)
    const tympanyBuffer = ref<AudioBuffer | null>(null)
    const cymbalBuffer = ref<AudioBuffer | null>(null)
    const sourceNode = ref<AudioBufferSourceNode | null>(null)
    const isPlaying = ref(false)

    const initAudio = async () => {
        audioContext.value ??= getAudioContext()
        // 3つの音声は並列に読み込む (読み込みに失敗したものは次回また試す)
        const [drum, timpani, cymbal] = await Promise.all([
            drumBuffer.value ?? loadBuffer(DRUM_URL),
            tympanyBuffer.value ?? loadBuffer(TIMPANI_URL),
            cymbalBuffer.value ?? loadBuffer(CYMBAL_URL),
        ])
        drumBuffer.value = drum
        tympanyBuffer.value = timpani
        cymbalBuffer.value = cymbal
    }

    const play = async (isLast: boolean = false) => {
        await initAudio()
        const buffer = isLast ? tympanyBuffer.value : drumBuffer.value
        if (!audioContext.value || !buffer) return
        if (isPlaying.value) return

        if (audioContext.value.state === 'suspended') {
            await audioContext.value.resume()
        }

        const source = audioContext.value.createBufferSource()
        source.buffer = buffer
        source.loop = true

        const gain = audioContext.value.createGain()
        gain.gain.value = isLast ? 1.5 : 0.8

        source.connect(gain)
        gain.connect(audioContext.value.destination)

        source.start()
        sourceNode.value = source
        isPlaying.value = true
    }

    const stop = (delay: number = 0) => {
        if (sourceNode.value && audioContext.value) {
            sourceNode.value.stop(audioContext.value.currentTime + delay)
            setTimeout(() => {
                sourceNode.value = null
                isPlaying.value = false
            }, delay * 1000)
        }
    }

    const playCymbal = async (delay: number = 0) => {
        await initAudio()
        if (!audioContext.value || !cymbalBuffer.value) return

        const source = audioContext.value.createBufferSource()
        source.buffer = cymbalBuffer.value

        const gain = audioContext.value.createGain()
        gain.gain.value = 0.8

        source.connect(gain)
        gain.connect(audioContext.value.destination)

        source.start(audioContext.value.currentTime + delay)
    }

    return {
        play,
        stop,
        playCymbal
    }
}
