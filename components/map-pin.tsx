import { useEffect } from 'react';
import { StyleSheet, View } from 'react-native';
import Animated, { useAnimatedStyle, useSharedValue, withSpring } from 'react-native-reanimated';
import Svg, { Circle, Path } from 'react-native-svg';

import { color } from '../lib/theme';

const WIDTH = 46;
const HEIGHT = 60;

export function MapPin({ lifted }: { lifted: boolean }) {
  const lift = useSharedValue(0);
  useEffect(() => {
    lift.value = withSpring(lifted ? 1 : 0, { duration: 350, dampingRatio: 0.6 });
  }, [lift, lifted]);
  const pin = useAnimatedStyle(() => ({ transform: [{ translateY: -16 * lift.value }] }));
  const shadow = useAnimatedStyle(() => ({
    opacity: 0.34 - 0.16 * lift.value,
    transform: [{ scale: 1 - 0.35 * lift.value }],
  }));
  return (
    <View style={styles.anchor}>
      <Animated.View style={[styles.shadow, shadow]} />
      <Animated.View style={[styles.pin, pin]}>
        <Svg width={WIDTH} height={HEIGHT} viewBox="0 0 46 60">
          <Path
            d="M23 59 C21 51 3 40 3 22.5 A20 20 0 0 1 43 22.5 C43 40 25 51 23 59 Z"
            fill={color.leaf}
            stroke="#FFFFFF"
            strokeWidth={2.5}
            strokeLinejoin="round"
          />
          <Circle cx={23} cy={22.5} r={12.5} fill="#FFFFFF" />
          <Path
            d="M22 31 v-8 c-5 .3 -8 -2.6 -8 -7 c4.600 0 7.600 2 8.600 5 c.7 -4.600 4 -7.300 9 -7.300 c0 5.600 -3.300 9 -7.900 9.300 v8 Z"
            fill={color.leaf}
          />
        </Svg>
      </Animated.View>
    </View>
  );
}

const styles = StyleSheet.create({
  anchor: {
    position: 'absolute',
    left: '50%',
    top: '50%',
    width: 0,
    height: 0,
    pointerEvents: 'none',
  },
  pin: { position: 'absolute', left: -WIDTH / 2, top: -HEIGHT },
  shadow: {
    position: 'absolute',
    left: -9,
    top: -4,
    width: 18,
    height: 8,
    borderRadius: 9,
    backgroundColor: '#000000',
  },
});
