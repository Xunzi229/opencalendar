import type { PointerEvent } from 'react'

const staticLight = window.matchMedia(
  '(prefers-reduced-motion: reduce), (prefers-reduced-transparency: reduce), (prefers-contrast: more), (forced-colors: active)',
)

export const glassLight = {
  onPointerMove(event: PointerEvent<HTMLElement>) {
    if (staticLight.matches) return
    const panel = event.currentTarget
    const bounds = panel.getBoundingClientRect()
    panel.style.setProperty('--light-x', `${event.clientX - bounds.left}px`)
    panel.style.setProperty('--light-y', `${event.clientY - bounds.top}px`)
  },
  onPointerLeave({ currentTarget }: PointerEvent<HTMLElement>) {
    currentTarget.style.removeProperty('--light-x')
    currentTarget.style.removeProperty('--light-y')
  },
}
