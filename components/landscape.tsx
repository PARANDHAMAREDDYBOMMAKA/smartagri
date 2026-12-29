import { LinearGradient } from 'expo-linear-gradient';
import { type ReactNode, useEffect } from 'react';
import { StyleSheet, View } from 'react-native';
import Animated, {
  Easing,
  useAnimatedStyle,
  useReducedMotion,
  useSharedValue,
  withDelay,
  withRepeat,
  withTiming,
} from 'react-native-reanimated';
import Svg, { Circle, Ellipse, G, Path } from 'react-native-svg';

import type { Sky } from '../lib/weather';

type Look = {
  sky: [string, string, string];
  far: string;
  middle: string;
  near: string;
  furrow: string;
};

const looks: Record<Sky, Look> = {
  clear: {
    sky: ['#235B78', '#39768E', '#BAD3C8'],
    far: '#86AB92',
    middle: '#4C8262',
    near: '#1D5A3E',
    furrow: '#34724F',
  },
  cloudy: {
    sky: ['#465B65', '#586E77', '#B9C5C2'],
    far: '#859E92',
    middle: '#4F7864',
    near: '#255341',
    furrow: '#3B6955',
  },
  rain: {
    sky: ['#30444D', '#465E67', '#90A5A5'],
    far: '#66837B',
    middle: '#3B6457',
    near: '#1C473A',
    furrow: '#2F5C4D',
  },
  night: {
    sky: ['#0E1A29', '#1B3044', '#42606B'],
    far: '#2F4F50',
    middle: '#1F3D3A',
    near: '#122A26',
    furrow: '#1E3B35',
  },
};

const furrows = Array.from({ length: 23 }, (_, i) => {
  const end = -340 + i * 52;
  const start = 236 + (end - 236) * 0.1;
  return `M${start} 109 Q${start + (end - start) * 0.35} 126 ${end} 170`;
}).join(' ');

const drops = Array.from({ length: 18 }, (_, i) => ({
  left: `${(i * 61 + 7) % 100}%` as const,
  delay: (i * 211) % 1100,
  duration: 900 + ((i * 83) % 300),
}));

function Drop({ left, delay, duration }: (typeof drops)[number]) {
  const fall = useSharedValue(0);
  useEffect(() => {
    fall.value = withDelay(
      delay,
      withRepeat(withTiming(1, { duration, easing: Easing.linear }), -1),
    );
  }, [delay, duration, fall]);
  const style = useAnimatedStyle(() => ({ transform: [{ translateY: -20 + fall.value * 460 }] }));
  return <Animated.View style={[styles.drop, { left }, style]} />;
}

function Land({ sky, look }: { sky: Sky; look: Look }) {
  const still = useReducedMotion();
  const rise = useSharedValue(still ? 0 : 18);
  useEffect(() => {
    rise.value = withTiming(0, { duration: 800, easing: Easing.out(Easing.cubic) });
  }, [rise]);
  const style = useAnimatedStyle(() => ({ transform: [{ translateY: rise.value }] }));
  return (
    <Animated.View style={[styles.land, style]}>
      <Svg width="100%" height="100%" viewBox="0 0 400 170" preserveAspectRatio="xMidYMax slice">
        {sky === 'clear' && <Circle cx={312} cy={46} r={19} fill="#F8E7BE" />}
        {sky === 'night' && <Circle cx={312} cy={34} r={11} fill="#DDE5E6" />}
        {(sky === 'cloudy' || sky === 'rain') && (
          <G fill="#FFFFFF" opacity={sky === 'rain' ? 0.1 : 0.18}>
            <Ellipse cx={300} cy={34} rx={92} ry={9} />
            <Ellipse cx={248} cy={24} rx={58} ry={7} />
            <Ellipse cx={70} cy={44} rx={76} ry={7} />
          </G>
        )}
        <Path
          d="M0 66 C50 46 96 44 150 60 C206 76 250 48 306 44 C346 41 374 50 400 56 V172 H0 Z"
          fill={look.far}
        />
        <Path
          d="M0 92 C70 70 140 78 204 90 C268 101 330 74 400 82 V172 H0 Z"
          fill={look.middle}
        />
        <Path d="M0 122 C90 104 270 98 400 116 V172 H0 Z" fill={look.near} />
        <Path d={furrows} stroke={look.furrow} strokeWidth={1.6} fill="none" />
      </Svg>
    </Animated.View>
  );
}

export function Landscape({
  sky,
  raining = false,
  children,
}: {
  sky: Sky;
  raining?: boolean;
  children: ReactNode;
}) {
  const still = useReducedMotion();
  const look = looks[sky];
  return (
    <LinearGradient colors={look.sky} locations={[0, 0.58, 1]} style={styles.scene}>
      <Land sky={sky} look={look} />
      {raining && !still && (
        <View style={[StyleSheet.absoluteFill, styles.passive]}>
          {drops.map((drop, i) => (
            <Drop key={i} {...drop} />
          ))}
        </View>
      )}
      {children}
    </LinearGradient>
  );
}

const styles = StyleSheet.create({
  scene: { overflow: 'hidden', paddingBottom: 150 },
  land: { position: 'absolute', left: 0, right: 0, bottom: -1, height: 170 },
  passive: { pointerEvents: 'none' },
  drop: {
    position: 'absolute',
    top: 0,
    width: 1,
    height: 13,
    backgroundColor: 'rgba(255,255,255,0.32)',
  },
});
