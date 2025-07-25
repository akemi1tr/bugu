'use client'


 // deneme için yaptım


import React from 'react';
import { motion, Variants } from 'framer-motion';

interface CrystalLoaderProps {
  slogan?: string;
}

const CrystalLoader: React.FC<CrystalLoaderProps> = ({ slogan }) => {
  
  const wPath = "M 50 50 L 100 150 L 150 75 L 200 150 L 250 50";
  
  const iconVariants: Variants = {
    hidden: {
      opacity: 0,
      pathLength: 0,
    },
    visible: {
      opacity: 1,
      pathLength: 1,
    }
  };

  const textVariants: Variants = {
    hidden: { opacity: 0, y: 20 },
    visible: { 
      opacity: 1, 
      y: 0,
      transition: { duration: 1, delay: 2 } 
    }
  };

  return (
    <div className="crystal-loader-container">
      <motion.svg
        xmlns="http://www.w3.org/2000/svg"
        viewBox="0 0 300 200"
        className="crystal-svg"
      >
        <defs>
          <filter id="crystal-glow" x="-50%" y="-50%" width="200%" height="200%">
            <feGaussianBlur stdDeviation="5" result="coloredBlur" />
            <feMerge>
              <feMergeNode in="coloredBlur" />
              <feMergeNode in="SourceGraphic" />
            </feMerge>
          </filter>
        </defs>
        
        <motion.path
          d={wPath}
          variants={iconVariants}
          initial="hidden"
          animate="visible"
          className="crystal-path"
          transition={{ duration: 2.5, ease: "easeInOut" }}
        />
      </motion.svg>
      
      {slogan && (
        <motion.p 
          className="crystal-slogan"
          variants={textVariants}
          initial="hidden"
          animate="visible"
        >
          {slogan}
        </motion.p>
      )}
    </div>
  );
};

export default CrystalLoader;